#!/bin/bash
# ubuntu-init 一键安装脚本
set -e

REPO="SCADA2019/ubuntu-init"
VERSION="0.1.0"
BINARY_URL="https://github.com/${REPO}/releases/download/v${VERSION}/ubuntu-init"

echo "安装 ubuntu-init v${VERSION}..."

# 检测架构
ARCH=$(uname -m)
case $ARCH in
    x86_64)  BINARY_URL="${BINARY_URL}-amd64" ;;
    aarch64) BINARY_URL="${BINARY_URL}-arm64" ;;
    *)       echo "不支持的架构: $ARCH"; exit 1 ;;
esac

# 下载
if command -v curl &>/dev/null; then
    sudo curl -sSL "$BINARY_URL" -o /usr/local/bin/ubuntu-init
elif command -v wget &>/dev/null; then
    sudo wget -q "$BINARY_URL" -O /usr/local/bin/ubuntu-init
else
    echo "需要 curl 或 wget"
    exit 1
fi

sudo chmod +x /usr/local/bin/ubuntu-init
echo "安装完成！运行: sudo ubuntu-init all"
