# ubuntu-init

Ubuntu 26.04 一键初始化工具。一个命令搞定换源、装工具、关 Snap、调 GNOME、配开发环境。

## 安装

```bash
# 下载二进制
curl -sSL https://github.com/gediscover/ubuntu-init/releases/latest/download/ubuntu-init -o /usr/local/bin/ubuntu-init
chmod +x /usr/local/bin/ubuntu-init

# 或者从源码编译
cargo install ubuntu-init
```

## 使用

```bash
# 一步到位（推荐）
sudo ubuntu-init all

# 或分步执行
ubuntu-init status      # 查看系统状态
sudo ubuntu-init mirror # 换源
sudo ubuntu-init tools  # 装基础工具
sudo ubuntu-init nosnap # 关 Snap
ubuntu-init gnome       # GNOME 优化
sudo ubuntu-init dev    # 装开发环境
sudo ubuntu-init chrome # 安装 Google Chrome（最新版，免密码）
sudo ubuntu-init inputmethod # 配置 fcitx5 + Rime 输入法
```

## 免费版 vs 付费版

| 功能 | 免费版 | 付费版 (19元) |
|------|--------|--------------|
| 换源 | ✅ | ✅ |
| 安装基础工具 | ✅ | ✅ |
| 关闭 Snap | ✅ | ✅ |
| GNOME 优化 | ✅ | ✅ |
| 安装开发环境 | ✅ | ✅ |
| 自定义配置 | ❌ | ✅ (YAML 配置) |
| 批量部署 | ❌ | ✅ (支持多机) |
| 配置导出/恢复 | ❌ | ✅ |
| 回滚操作 | ❌ | ✅ |
| 长期更新 | ❌ | 12 个月 |

## 开发

```bash
git clone https://github.com/gediscover/ubuntu-init
cd ubuntu-init
cargo build --release
./target/release/ubuntu-init
```

License: MIT (免费版) / 商业授权 (付费版)
