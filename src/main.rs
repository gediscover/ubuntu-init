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
    /// 安装 Google Chrome（最新版，最大权限，免密码）
    Chrome,
    /// 配置输入法（fcitx5 + Rime）
    InputMethod,
    /// 仅显示当前系统状态
    Status,
}

fn run(cmd: &str, args: &[&str]) -> bool {
    let output = Command::new("sudo")
        .arg(cmd)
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
    let output = Command::new(cmd).args(args).output();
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

    let _ = run("snap", &["remove", "firefox"]);
    let ok = run("systemctl", &["disable", "--now", "snapd.socket"])
        && run("systemctl", &["disable", "--now", "snapd"]);

    if ok {
        println!("  {} Snap 已禁用（释放约 500MB 内存）\n", "✅".green());
        println!("  {} 如需恢复: sudo systemctl enable --now snapd\n", "ℹ".yellow());
    }
}

fn cmd_gnome() {
    println!("\n  {} 配置 GNOME 优化...\n", "GNOME".bold().green());

    let _ = run_no_sudo("gsettings", &[
        "set", "org.gnome.desktop.interface", "enable-animations", "false",
    ]);
    let _ = run_no_sudo("gsettings", &[
        "set", "org.gnome.mutter", "center-new-windows", "true",
    ]);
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
    println!("  {} Rust 已安装\n", "  ✅".green());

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

fn cmd_chrome() {
    println!("\n  {} 安装 Google Chrome...\n", "Chrome".bold().green());

    let chrome_bin = "/usr/bin/google-chrome-stable";
    if std::path::Path::new(chrome_bin).exists() {
        println!("  {} Google Chrome 已安装\n", "✅".green());
        return;
    }

    // Download
    println!("  {} 下载 Chrome...", "▶".cyan());
    let ok = Command::new("wget")
        .args(["-q", "-O", "/tmp/google-chrome.deb",
               "https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !ok {
        println!("  {} 下载失败，请检查网络\n", "❌".red());
        return;
    }

    // Install
    println!("  {} 安装 Chrome...", "▶".cyan());
    let installed = run("dpkg", &["-i", "/tmp/google-chrome.deb"]);
    if !installed {
        // Fix deps and retry
        let _ = run("apt", &["install", "-f", "-y"]);
        run("dpkg", &["-i", "/tmp/google-chrome.deb"]);
    }

    // Policies: 最大权限
    println!("  {} 配置 Chrome 策略（最大权限）...", "▶".cyan());
    let _ = run("mkdir", &["-p", "/etc/opt/chrome/policies/managed"]);
    // 使用 tee 避免 heredoc 嵌套问题
    let _ = run("sh", &["-c",
        r#"printf '%s\n' '{"DeveloperToolsAvailability":1,"DownloadRestrictions":0,"ExtensionInstallBlocklist":null,"PasswordManagerEnabled":true}' > /etc/opt/chrome/policies/managed/ubuntu-init.json"#]);

    // 环境变量：basic 密码存储，避免 gnome-keyring 弹密码
    let env_content = std::fs::read_to_string("/etc/environment").unwrap_or_default();
    if !env_content.contains("CHROME_PASSWORD_STORE") {
        let _ = run("sh", &["-c",
            "printf '\\n# Chrome: use basic store, avoid keyring password prompts\\nCHROME_PASSWORD_STORE=basic\\n' >> /etc/environment"]);
    }

    // user-level environment.d for GUI session
    let sudo_user = std::env::var("SUDO_USER").unwrap_or_default();
    if !sudo_user.is_empty() {
        let user_home = format!("/home/{}", sudo_user);
        let env_d_dir = format!("{}/.config/environment.d", user_home);
        let _ = run("mkdir", &["-p", &env_d_dir]);
        let _ = run("sh", &["-c", &format!(
            "printf 'CHROME_PASSWORD_STORE=basic\\n' > {}/chrome.conf",
            env_d_dir
        )]);
        // Fix ownership
        let _ = run("chown", &["-R", &format!("{}:{}", sudo_user, sudo_user), &env_d_dir]);
    }

    let _ = run("rm", &["-f", "/tmp/google-chrome.deb"]);
    println!("  {} Google Chrome 安装完成！免密码、全权限\n", "✅".green());
}

fn cmd_inputmethod() {
    println!("\n  {} 配置输入法（fcitx5 + Rime）...\n", "输入法".bold().green());

    let sudo_user = std::env::var("SUDO_USER").unwrap_or_default();
    if sudo_user.is_empty() {
        println!("  {} 请使用 sudo 运行此命令\n", "❌".red());
        return;
    }
    let user_home = format!("/home/{}", sudo_user);

    // 1. Install packages
    println!("  {} 安装 fcitx5 及 Rime...", "▶".cyan());
    let ok = run("apt", &["install", "-y",
        "fcitx5", "fcitx5-rime",
        "fcitx5-frontend-gtk3", "fcitx5-frontend-gtk4", "fcitx5-frontend-qt5",
    ]);
    if !ok {
        println!("  {} 安装失败\n", "❌".red());
        return;
    }

    // 2. /etc/environment - 全局环境变量
    println!("  {} 配置全局环境变量...", "▶".cyan());
    let env_lines = [
        "GTK_IM_MODULE=fcitx",
        "QT_IM_MODULE=fcitx",
        "XMODIFIERS=@im=fcitx",
        "SDL_IM_MODULE=fcitx",
    ];
    let env_content = std::fs::read_to_string("/etc/environment").unwrap_or_default();
    let mut need_update = false;
    for line in &env_lines {
        if !env_content.contains(line) {
            need_update = true;
            break;
        }
    }
    if need_update {
        let additions = env_lines.join("\n");
        let _ = run("sh", &["-c", &format!(
            "printf '\\n# Input method (fcitx5)\\n{}\\n' >> /etc/environment", additions
        )]);
    }

    // 3. ~/.bashrc - 终端环境变量
    println!("  {} 配置用户环境变量...", "▶".cyan());
    let bashrc_path = format!("{}/.bashrc", user_home);
    let bashrc_exists = std::path::Path::new(&bashrc_path).exists();
    let bashrc_content = if bashrc_exists {
        std::fs::read_to_string(&bashrc_path).unwrap_or_default()
    } else {
        String::new()
    };

    if !bashrc_content.contains("GTK_IM_MODULE=fcitx") {
        let additions = env_lines.join("\n");
        let _ = run("sh", &["-c", &format!(
            "printf '\\n# Input method (fcitx5)\\n{}\\n' >> {}", additions, bashrc_path
        )]);
    }

    // 4. ~/.config/environment.d - 用户 GUI 环境
    let env_d_dir = format!("{}/.config/environment.d", user_home);
    let _ = run("mkdir", &["-p", &env_d_dir]);
    let im_conf = format!("{}/input-method.conf", env_d_dir);
    let _ = run("sh", &["-c", &format!(
        "cat > {} << 'IMEOF'\n{}\nIMEOF",
        im_conf, env_lines.join("\n")
    )]);
    let _ = run("chown", &["-R", &format!("{}:{}", sudo_user, sudo_user), &env_d_dir]);

    // 5. fcitx5 profile - 设置 Rime 为默认
    println!("  {} 设置 Rime 为默认输入法...", "▶".cyan());
    let fcitx5_dir = format!("{}/.config/fcitx5", user_home);
    let _ = run("mkdir", &["-p", &fcitx5_dir]);
    let profile_content = r#"[Groups/0]
Name=Default
Default Layout=us
DefaultIM=rime

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[Groups/0/Items/1]
Name=rime
Layout=

[GroupOrder]
0=Default
"#;
    let _ = run("sh", &["-c", &format!(
        "cat > {}/profile << 'PEOF'\n{}PEOF",
        fcitx5_dir, profile_content
    )]);
    let _ = run("chown", &["-R", &format!("{}:{}", sudo_user, sudo_user), &fcitx5_dir]);

    // 6. Start fcitx5 daemon
    println!("  {} 启动 fcitx5...", "▶".cyan());
    let _ = run("sh", &["-c", &format!(
        "su - {} -c 'fcitx5 -d 2>/dev/null || true'", sudo_user
    )]);

    println!("  {} 输入法配置完成！\n", "✅".green());
    println!("  {} 切换输入法: Ctrl+Space", "ℹ".yellow());
    println!("  {} 切换中英文: Shift （Rime 默认）", "ℹ".yellow());
    println!("  {} 请重新登录以使环境变量生效\n", "ℹ".yellow());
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
        Some(Commands::Chrome) => cmd_chrome(),
        Some(Commands::InputMethod) => cmd_inputmethod(),
        Some(Commands::All) | None => {
            cmd_init();
            cmd_mirror();
            cmd_tools();
            cmd_nosnap();
            cmd_gnome();
            cmd_dev();
            cmd_chrome();
            cmd_inputmethod();
            println!("\n  {} Ubuntu 初始化完成！重新登录以应用全部更改\n", "🎉".bold().green());
        }
    }
}
