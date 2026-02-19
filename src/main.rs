use std::fs;
use std::io::{self};
use std::path::Path;
use std::process::Command;
use colored::*;
use clap::Parser;
use is_root::is_root;
use online::check;
use std::process;


#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long)]
    timeout: Option<u64>,

    #[arg(long)]
    install: bool,

    #[arg(long)]
    uninstall: bool,
}

const LOGO :&str = r#" _____ _   _        ___  ____    ____  _  ____  __
| ____| \ | |      / _ \/ ___|  |  _ \| |/ /  \/  |
|  _| |  \| |_____| | | \___ \  | |_) | ' /| |\/| |
| |___| |\  |_____| |_| |___) | |  __/| . \| |  | |
|_____|_| \_|      \___/|____/  |_|   |_|\_\_|  |_|

EN-OS Pacman-key Manager
"#;

fn pacman_info() -> io::Result<()> {
    let _ = Command::new("clear").status();
    let install = check_install();
    println!("{}", LOGO.magenta());
    println!("{}", "PACMAN INFO".blue());

    if install {
        println!("{}", "Pacman service installed!".green());
    } else {
        println!("{}", "Pacman service is not installed".red());
    }
    run_cmd("pacman", &["--version"])?;
    println!("{}", "For help, pacman-keys-manager -h".blue());
    Ok(())
}

fn check_install() -> bool {
    let path = "/etc/systemd/system/pacman-key-manager.service";
    let path = Path::new(&path);
    match path.exists() {
        true => match fs::metadata(path) {
            Ok(data) => !matches!(data.len(), 0),
            Err(e) => {
                println!("Error {e}");
                false
            }
        },
        false => false,
    }
}

fn run_cmd(cmd: &str, args: &[&str]) -> io::Result<()> {
    let cmd_status = Command::new(cmd).args(args).status()?;

    match cmd_status.success() {
        true => Ok(()),
        false => Err(std::io::Error::other(
            format!("Ошибка в выполнении команды {}", cmd),
        )),
    }
}

fn pkm_uninstall() -> io::Result<()> {
    println!("{}", "Uninstalling..".yellow());

    run_cmd("systemctl", &["daemon-reload"])?;
    run_cmd("systemctl", &["stop", "pacman-key-manager.service"])?;
    run_cmd("systemctl", &["disable", "pacman-key-manager.service"])?;

    let path = "/etc/systemd/system/pacman-key-manager.service";
    let path = Path::new(&path);
    match path.exists() {
        true => {
            fs::remove_file(path)?;
            Ok(())
        }
        false => {
            Ok(())
        }
    }
}

fn pkm_install(timeout: u64) -> io::Result<()> {
    let service_path = "/etc/systemd/system/pacman-key-manager.service";
    let service_path = Path::new(&service_path);
    let config = format!(
        r#"
[Unit]
Description=Pacman Keys Initialization
Description[ru]=Инициализация ключей Pacman
After=network.target
Before=multi-user.target
ConditionPathExists=/usr/bin/pacman-key

ConditionPathExists=|/etc/pacman.d/gnupg

DefaultDependencies=yes

[Service]
Type=oneshot
ExecStart=/usr/bin/pacman-key-manager -t {}
RemainAfterExit=yes
TimeoutSec={}
Restart=no
Nice=19
IOSchedulingClass=idle
User=root

NoNewPrivileges=yes
PrivateTmp=yes
ProtectHome=yes
ProtectSystem=full

ReadWriteDirectories=/etc/pacman.d/gnupg
ReadWriteDirectories=/var/log

StandardOutput=journal
StandardError=journal
SyslogIdentifier=pacman-keys-init

[Install]
WantedBy=multi-user.target
"#, timeout, timeout);

    fs::write(service_path, config)?;

    run_cmd("systemctl", &["daemon-reload"])?;
    run_cmd("systemctl", &["enable", "pacman-key-manager.service"])?;
    run_cmd("systemctl", &["start", "pacman-key-manager.service"])?;

    println!("{}", "Pacman key manager has been installed!".green());
    Ok(())
}

fn pkm_start(timeout: u64) -> io::Result<()> {
    println!("Pacman-key Service starting..");

    match check(Some(timeout)).is_ok() {
        true => {
            run_cmd("pacman-key", &["--init"])?;
            run_cmd("pacman-key", &["populate", "archlinux"])?;
            Ok(())
        }

        false => Err(std::io::Error::other(
            "Нет подключения к интернету!".to_string()),
        ),
    }
}

fn main() -> io::Result<()> {
    let _ = Command::new("clear").status();
    println!("{}", LOGO.magenta());
    println!("{}", "By Endscape".blue());
    let _install_check = check_install();
    let args = Args::parse();

    if args.install {
        if is_root() {
            println!("{}", "Processing installation...".red());
        } else {
            println!("{}", "Run program with sudo!".red());
            process::exit(0);
        }
        let timeout = args.timeout.unwrap_or(180);
        pkm_install(timeout)?;
    } else if args.uninstall {
        pkm_uninstall()?;
    } else if args.timeout.is_some() {
        if is_root() {
            println!("{}", "Key --init start...".red());
        } else {
            println!("{}", "Run program with sudo!".red());
            process::exit(0);
        }
        let timeout = args.timeout.unwrap_or(180);
        pkm_start(timeout)?;
    } else {
        pacman_info()?;
    }
    Ok(())
}
