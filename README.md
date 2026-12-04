cf-warp-wireguard-gen
用于为 Cloudflare WARP 生成 WireGuard 配置文件的 CLI 工具。

功能
为标准 Cloudflare WARP 生成 WireGuard 配置
支持 WARP+ 许可证密钥
通过 JWT 令牌注册 Cloudflare Zero Trust (Teams) 认证
可选择保存凭证以供后续重复使用
安装
来自源文件
cargo install --path .
从源代码构建
cargo build --release
该二进制文件将在以下位置提供target/release/cf-warp-wireguard-gen：

用法
基本用法（免费 WARP）
cf-warp-wireguard-gen > warp.conf
附带 WARP+ 许可证
cf-warp-wireguard-gen --license YOUR_WARP_PLUS_LICENSE > warp.conf
Cloudflare 零信任（Teams）注册
cf-warp-wireguard-gen --teams-jwt YOUR_JWT_TOKEN > warp.conf
获取 JWT 令牌
访问https://<team-name>.cloudflareaccess.com/warp
像使用官方 WARP 客户端一样进行身份验证
从页面源代码中提取 JWT 令牌，或使用浏览器控制台：
console.log(document.querySelector("meta[http-equiv='refresh']").content.split("=")[2])
命令行选项
Options:
  -l, --license <LICENSE>          WARP+ license key (purchased through the official 1.1.1.1 app)
  -t, --teams-jwt <TEAMS_JWT>      Cloudflare for Teams JWT token for Zero Trust enrollment
  -n, --device-name <DEVICE_NAME>  Device name shown in the Zero Trust dashboard (only with --teams-jwt)
  -s, --serial-number <SERIAL>     Device serial number (only with --teams-jwt)
  -m, --device-model <MODEL>       Device model name displayed in the 1.1.1.1 app [default: PC]
      --save-credentials <PATH>    Output credentials as JSON (for later reuse)
  -h, --help                       Print help
  -V, --version                    Print version
正在保存凭据
保存凭据以供日后重复使用：

cf-warp-wireguard-gen --save-credentials credentials.json > warp.conf
输出
该工具会将标准的 WireGuard 配置文件输出到标准输出：

[Interface]
PrivateKey = <base64-encoded-private-key>
Address = <tunnel-ip>/32
DNS = 1.1.1.1

[Peer]
PublicKey = <base64-encoded-public-key>
AllowedIPs = 0.0.0.0/0, ::/0
Endpoint = <warp-endpoint>
PersistentKeepalive = 25
对于 Teams 注册，客户端 ID（保留字段）也会打印到 stderr。

依赖项
该工具使用warp-wireguard-gen库。

许可
本项目采用 GNU 通用公共许可证 v3.0 授权 - 有关详细信息，请参阅LICENSE文件。

免责声明
此工具与 Cloudflare 无任何关联。使用风险自负，并请遵守 Cloudflare 的服务条款。
