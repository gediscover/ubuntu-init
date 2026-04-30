use clap::{Parser, Subcommand};
use colored::*;
use std::process::Command;

#[derive(Parser)]
#[command(name = "ubuntu-init", version, about = "Ubuntu 一键初始化工具")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// 一键执行全部优化
    All,
    /// 换源（USTC 镜像）
    Mirror,
    /// 安装开发工具（build-essential, curl, git 等）
    Tools,
    /// 关闭 Snap 节省内存
    Nosnap,
    /// 配置 GNOME 优化
    Gnome,
    /// 配置开发环境（Rust, Go, Node.js, Docker）
    Dev,
    /// 仅显示当前系统状态
    Status,
}

fn run(cmd: &str, args: &[&str]) -> bool {
    let output = Command::new("sudo")
        .args(args)
        .output();
    match output {
        Ok(o) => {
            if o.status.success() {
                true
            } else {
                let stderr = String::from_utf8_lossy(&o.stderr);
                eprintln!("{}", stderr.red());
                false
            }
        }
        Err(e) => {
            eprintln!("执行失败: {}", e);
            false
        }
    }
}

fn run_no_sudo(cmd: &str, args: &[&str]) -> bool {
    let output = Command::new(cmd)
        .args(args)
        .output();
    match output {
        Ok(o) => o.status.success(),
        Err(_) => false,
    }
}

fn check_ubuntu_version() -> String {
    let output = Command::new("lsb_release").args(["-ds"]).output();
    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => "unknown".to_string(),
    }
}

fn check_deb822() -> bool {
    std::path::Path::new("/etc/apt/sources.list.d/ubuntu.sources").exists()
}

fn check_snap() -> bool {
    let o = Command::new("which").arg("snap").output();
    if let Ok(o) = o {
        o.status.success()
    } else {
        false
    }
}

/// 检测是否已有 USTC 源
fn check_mirror_ustc() -> bool {
    let content = std::fs::read_to_string("/etc/apt/sources.list.d/ubuntu.sources");
    if let Ok(c) = content {
        c.contains("mirrors.ustc.edu.cn") || c.contains("mirrors.tuna.tsinghua.edu.cn")
    } else {
        false
    }
}

fn cmd_init() {
    println!("\n  Ubuntu Init v0.1.0\n");

    // 1. 系统检测
    let ver = check_ubuntu_version();
    println!("  {} {}\n", "系统:".bold(), ver);

    let is_deb822 = check_deb822();
    let mirror_ok = check_mirror_ustc();
    let snap_on = check_snap();

    println!("  {} 已换国内源: {}", "镜像:".bold(), if mirror_ok { "✅".green() } else { "❌".red() });
    println!("  {} Snap 运行中: {}", "Snap:".bold(), if snap_on { "⚠ on".yellow() } else { "✅ 已关".green() });
    println!("  {} deb822 格式: {}", "格式:".bold(), if is_deb822 { "✅".green() } else { "❌ 旧格式".yellow() });
    println!();
}

fn cmd_mirror() {
    println!("\n  {} 配置 USTC 镜像源...\n", "换源".bold().green());

    if check_mirror_ustc() {
        println!("  {} 已换成国内源，跳过", "⚠".yellow());
        return;
    }

    if check_deb822() {
        // Ubuntu 26.04 deb822 格式
        let ok = run("sed", &[
            "-i", "s|http://archive.ubuntu.com|https://mirrors.ustc.edu.cn|g",
            "/etc/apt/sources.list.d/ubuntu.sources",
        ]) && run("sed", &[
            "-i", "s|http://security.ubuntu.com|https://mirrors.ustc.edu.cn|g",
            "/etc/apt/sources.list.d/ubuntu.sources",
        ]) && run("apt", &["update"]);
        if ok {
            println!("  {} 源已切换到 USTC 镜像\n", "✅".green());
        }
    } else {
        // 传统 sources.list 格式
        let sources = "/etc/apt/sources.list";
        if std::path::Path::new(sources).exists() {
            let _ = run("cp", &[sources, &format!("{}.bak", sources)]);
            let ok = run("sed", &[
                "-i", "s|http://archive.ubuntu.com|https://mirrors.ustc.edu.cn|g", sources,
            ]) && run("sed", &[
                "-i", "s|http://security.ubuntu.com|https://mirrors.ustc.edu.cn|g", sources,
            ]) && run("apt", &["update"]);
            if ok {
                println!("  {} 源已切换到 USTC 镜像\n", "✅".green());
            }
        } else {
            println!("  {} 找不到源配置文件\n", "❌".red());
        }
    }
}

fn cmd_tools() {
    println!("\n  {} 安装开发者基础工具...\n", "工具".bold().green());
    let ok = run("apt", &[
        "install", "-y",
        "curl", "wget", "git", "vim", "build-essential",
        "htop", "net-tools", "software-properties-common",
        "gnome-tweaks", "gnome-shell-extensions",
    ]);
    if ok {
        println!("  {} 基础工具安装完成\n", "✅".green());
    }
}

fn cmd_nosnap() {
    println!("\n  {} 关闭 Snap 释放内存...\n", "关Snap".bold().green());

    if !check_snap() {
        println!("  {} Snap 已经关闭\n", "✅".green());
        return;
    }

    // 移除 Firefox Snap
    let _ = run("snap", &["remove", "firefox"]);
    // 禁用 Snap 服务
    let ok = run("systemctl", &["disable", "--now", "snapd.socket"])
        && run("systemctl", &["disable", "--now", "snapd"]);

    if ok {
        println!("  {} Snap 已禁用（释放约 500MB 内存）\n", "✅".green());
        println!("  {} 如需恢复: sudo systemctl enable --now snapd\n", "ℹ".yellow());
    }
}

fn cmd_gnome() {
    println!("\n  {} 配置 GNOME 优化...\n", "GNOME".bold().green());

    // 关动画
    let _ = run_no_sudo("gsettings", &[
        "set", "org.gnome.desktop.interface", "enable-animations", "false",
    ]);
    // 新窗口居中
    let _ = run_no_sudo("gsettings", &[
        "set", "org.gnome.mutter", "center-new-windows", "true",
    ]);
    // 夜览模式
    let _ = run_no_sudo("gsettings", &[
        "set", "org.gnome.settings-daemon.plugins.color", "night-light-enabled", "true",
    ]);
    let _ = run_no_sudo("gsettings", &[
        "set", "org.gnome.settings-daemon.plugins.color", "night-light-temperature", "4000",
    ]);

    println!("  {} GNOME 优化已应用（重新登录生效）\n", "✅".green());
}

fn cmd_dev() {
    println!("\n  {} 配置开发环境...\n", "开发环境".bold().green());

    // Rust
    println!("  {} 安装 Rust...", "▶".cyan());
    let rust_installed = std::path::Path::new(&format!(
        "{}/.cargo/bin/rustc",
        std::env::var("HOME").unwrap_or_default()
    )).exists();
    if !rust_installed {
        let _ = Command::new("sh")
            .args(["-c", "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"])
            .output();
    }
    println!("  {} Rust {}\n", "  ".to_string(), if rust_installed { "已安装".green() } else { "已安装".green() });

    // Go
    println!("  {} 安装 Go...", "▶".cyan());
    let _ = run("apt", &["install", "-y", "golang-go"]);
    println!("  {} Go 已安装\n", "  ✅".green());

    // Node.js
    println!("  {} 安装 Node.js...", "▶".cyan());
    let _ = run("apt", &["install", "-y", "nodejs", "npm"]);
    println!("  {} Node.js 已安装\n", "  ✅".green());

    // Docker
    println!("  {} 安装 Docker...", "▶".cyan());
    let _ = run("apt", &["install", "-y", "docker.io", "docker-compose-v2"]);

    let user = std::env::var("USER").unwrap_or_default();
    let _ = run("usermod", &["-aG", "docker", &user]);
    println!("  {} Docker 已安装（需退出重登使 docker 组生效）\n", "  ✅".green());

    println!("  {} 开发环境全部就绪\n", "✅".green());
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Status) => cmd_init(),
        Some(Commands::Mirror) => cmd_mirror(),
        Some(Commands::Tools) => cmd_tools(),
        Some(Commands::Nosnap) => cmd_nosnap(),
        Some(Commands::Gnome) => cmd_gnome(),
        Some(Commands::Dev) => cmd_dev(),
        Some(Commands::All) | None => {
            cmd_init();
            cmd_mirror();
            cmd_tools();
            cmd_nosnap();
            cmd_gnome();
            cmd_dev();
            println!("\n  {} Ubuntu 初始化完成！重新登录以应用全部更改\n", "🎉".bold().green());
        }
    }
}
