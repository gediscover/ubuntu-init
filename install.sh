#!/bin/bash
# ubuntu-init 一键安装脚本
set -e

REPO="gediscover/ubuntu-init"
VERSION="0.1.0"
BINARY_URL="https://github.com/${REPO}/releases/download/v${VERSION}/ubuntu-init"

echo "安装 ubuntu-init v${VERSION}..."

ARCH=$(uname -m)
# 当前仅提供 x86_64 二进制
case $ARCH in
    x86_64)  : ;;  # 直接使用默认名称
    aarch64) echo "暂不支持 ARM64 架构，请从源码编译"; exit 1 ;;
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
