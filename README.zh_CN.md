[English](/README.md) | | [中文](/README.zh_CN.md)

# cf-warp-wireguard-gen

用于为Cloudflare wARP 生成 WireGuard 配置文件的CLI工具

## 功能

- 为标准 Cloudflare WARP 生成 WireGuard 配置
- 支持 WARP+ 许可证密钥
- 通过 JWT 令牌注册 Cloudflare Zero Trust (Teams) 认证
- 可选择保存凭证以供后续重复使用

## 安装

### 来自源文件

- 打开存放 cf-warp-wireguard-gen.exe 的文件夹，在文件夹空白处按住 Shift 键 + 鼠标右键，选择 “在此处打开 PowerShell 窗口”（或“在终端中打开”）
- 输入以下命令（将 <粘贴你的JWT_TOKEN> 替换为刚刚复制的字符串），按回车.

```bash
.\cf-warp-wireguard-gen.exe --teams-jwt "<粘贴你的JWT_TOKEN>" --device-name "Windows-PC" > wg-teams.conf
``` 



## Usage

### Basic usage (free WARP)

```bash
cf-warp-wireguard-gen > warp.conf
```

### With WARP+ license

```bash
cf-warp-wireguard-gen --license YOUR_WARP_PLUS_LICENSE > warp.conf
```

### Cloudflare Zero Trust (Teams) enrollment

```bash
cf-warp-wireguard-gen --teams-jwt YOUR_JWT_TOKEN > warp.conf
```

#### Obtaining the JWT token

1. Visit `https://<team-name>.cloudflareaccess.com/warp`
2. Authenticate as you would with the official WARP client
3. Extract the JWT token from the page source or use browser console:
   ```javascript
   console.log(document.querySelector("meta[http-equiv='refresh']").content.split("=")[2])
   ```

### Command-line options

```
Options:
  -l, --license <LICENSE>          WARP+ license key (purchased through the official 1.1.1.1 app)
  -t, --teams-jwt <TEAMS_JWT>      Cloudflare for Teams JWT token for Zero Trust enrollment
  -n, --device-name <DEVICE_NAME>  Device name shown in the Zero Trust dashboard (only with --teams-jwt)
  -s, --serial-number <SERIAL>     Device serial number (only with --teams-jwt)
  -m, --device-model <MODEL>       Device model name displayed in the 1.1.1.1 app [default: PC]
      --save-credentials <PATH>    Output credentials as JSON (for later reuse)
  -h, --help                       Print help
  -V, --version                    Print version
```

### Saving credentials

To save credentials for later reuse:

```bash
cf-warp-wireguard-gen --save-credentials credentials.json > warp.conf
```

## Output

The tool outputs a standard WireGuard configuration file to stdout:

```ini
[Interface]
PrivateKey = <base64-encoded-private-key>
Address = <tunnel-ip>/32
DNS = 1.1.1.1

[Peer]
PublicKey = <base64-encoded-public-key>
AllowedIPs = 0.0.0.0/0, ::/0
Endpoint = <warp-endpoint>
PersistentKeepalive = 25
```

For Teams enrollment, the Client ID (Reserved field) is also printed to stderr.

## Dependencies

This tool uses the [warp-wireguard-gen](https://crates.io/crates/warp-wireguard-gen) library.

## License

This project is licensed under the GNU General Public License v3.0 - see the [LICENSE](LICENSE) file for details.

## Disclaimer

This tool is not affiliated with Cloudflare. Use at your own risk and in accordance with Cloudflare's Terms of Service.
