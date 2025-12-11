use base64::{engine::general_purpose::STANDARD, Engine};
use clap::Parser;
use warp_wireguard_gen::{register, RegistrationOptions, TeamsEnrollment};

/// CLI tool to generate WireGuard configs for Cloudflare WARP
#[derive(Parser, Debug)]
#[command(name = "cf-warp-wireguard-gen")]
#[command(version, about, long_about = None)]
struct Args {
    /// Warp+ license key (purchased through the official 1.1.1.1 app)
    #[arg(short, long)]
    license: Option<String>,

    /// Cloudflare for Teams JWT token for Zero Trust enrollment.
    /// 
    /// To obtain the JWT token:
    /// 1. Visit https://<team-name>.cloudflareaccess.com/warp
    /// 2. Authenticate as you would with the official WARP client
    /// 3. Extract the JWT token from the page source or use browser console:
    ///    console.log(document.querySelector("meta[http-equiv='refresh']").content.split("=")[2])
    #[arg(short = 't', long = "teams-jwt", verbatim_doc_comment)]
    teams_jwt: Option<String>,

    /// Device name shown in the Zero Trust dashboard (only used with --teams-jwt)
    #[arg(short = 'n', long = "device-name")]
    device_name: Option<String>,

    /// Device serial number (only used with --teams-jwt)
    #[arg(short = 's', long = "serial-number")]
    serial_number: Option<String>,

    /// Device model name displayed in the 1.1.1.1 app
    #[arg(short = 'm', long, default_value = "PC")]
    device_model: String,

    /// Output credentials as JSON (for later reuse)
    #[arg(long)]
    save_credentials: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Warn if teams-only options are used without teams JWT
    if args.teams_jwt.is_none() {
        if args.device_name.is_some() {
            eprintln!("Warning: --device-name is only used with --teams-jwt");
        }
        if args.serial_number.is_some() {
            eprintln!("Warning: --serial-number is only used with --teams-jwt");
        }
    }

    // Build teams enrollment if JWT provided
    let teams = args.teams_jwt.map(|jwt_token| TeamsEnrollment {
        jwt_token,
        device_name: args.device_name,
        serial_number: args.serial_number,
    });

    let options = RegistrationOptions {
        device_model: args.device_model,
        license_key: args.license,
        teams,
    };

    eprintln!("Registering with Cloudflare WARP...");

    let (config, credentials) = register(options).await?;

    // Output WireGuard config
    let private_key_b64 = STANDARD.encode(config.private_key);
    let peer_public_key_b64 = STANDARD.encode(config.peer_public_key);

    println!("[Interface]");
    println!("PrivateKey = {}", private_key_b64);
    println!("Address = {}/32", config.tunnel_ip);
    println!("DNS = 1.1.1.1");
    println!();
    println!("[Peer]");
    println!("PublicKey = {}", peer_public_key_b64);
    println!("AllowedIPs = 0.0.0.0/0, ::/0");
    println!("Endpoint = {}", config.peer_endpoint);
    if let Some(keepalive) = config.keepalive_seconds {
        println!("PersistentKeepalive = {}", keepalive);
    }

    // Print client ID info if available (useful for Teams)
    if let Some(client_id) = credentials.client_id_hex() {
        eprintln!();
        eprintln!("# Client ID (Reserved field): {}", client_id);
    }

    // Save credentials if requested
    if let Some(path) = args.save_credentials {
        let json = serde_json::to_string_pretty(&credentials)?;
        std::fs::write(&path, &json)?;
        eprintln!();
        eprintln!("Credentials saved to: {}", path);
    }

    Ok(())
}
