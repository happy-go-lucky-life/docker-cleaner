use clap::{Parser, Subcommand};
use std::process::{Command, Output};
use std::str;

/// Dockerリソース管理ツール
#[derive(Parser)]
#[command(
    author = "あなたの名前",
    version = "1.0",
    about = "Dockerのコンテナ、イメージ、ネットワーク、ボリュームを管理するCLIツール",
    long_about = "このツールを使えば、Dockerリソースの一覧表示や未使用リソースの削除が簡単に行えます。\nリソースを選択して操作することも、一括操作することも可能です。"
)]
struct Cli {
    /// 実行するコマンドを選択
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Dockerリソースの一覧を表示
    List {
        /// 一覧を表示するリソースの種類 (指定しない場合は全て表示)
        #[arg(short = 'r', long, value_enum, help = "表示するリソースの種類 (containers, images, networks, volumes)")]
        resource: Option<ResourceType>,
    },
    /// Dockerリソースを削除
    Clean {
        /// 削除対象のリソース (指定しない場合は全て削除)
        #[arg(short = 't', long, value_enum, help = "削除対象のリソース (all, containers, images, volumes, networks)")]
        target: Option<CleanTarget>,
    },
    /// 全てのコンテナを停止
    StopAll,
    /// 全てのリソースを削除
    CleanAll,
}

/// リスト表示するリソースの種類
#[derive(clap::ValueEnum, Clone)]
enum ResourceType {
    Containers,
    Images,
    Networks,
    Volumes,
}

/// クリーンアップ対象のリソース
#[derive(clap::ValueEnum, Clone)]
enum CleanTarget {
    All,
    Containers,
    Images,
    Volumes,
    Networks,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::List { resource } => {
            if let Some(resource) = resource {
                match resource {
                    ResourceType::Containers => list_containers(),
                    ResourceType::Images => list_images(),
                    ResourceType::Networks => list_networks(),
                    ResourceType::Volumes => list_volumes(),
                }
            } else {
                // リソース未指定時、全て表示
                println!("--- 全てのリソースの一覧 ---");
                list_containers();
                list_images();
                list_networks();
                list_volumes();
            }
        }
        Commands::Clean { target } => {
            if let Some(target) = target {
                match target {
                    CleanTarget::All => clean_all_resources(),
                    CleanTarget::Containers => clean_containers(),
                    CleanTarget::Images => clean_images(),
                    CleanTarget::Volumes => clean_volumes(),
                    CleanTarget::Networks => clean_networks(),
                }
            } else {
                // ターゲット未指定時、全て削除
                println!("--- 全ての未使用リソースを削除 ---");
                clean_all_resources();
            }
        }
        Commands::StopAll => stop_all_containers(),
        Commands::CleanAll => {
            stop_all_containers();
            clean_all_resources();
        }
    }
}

fn clean_all_resources() {
    clean_containers();
    clean_images();
    clean_volumes();
    clean_networks();
}

/// 全てのコンテナを停止
fn stop_all_containers() {
    println!("--- 全ての実行中のコンテナを停止 ---");
    let output = Command::new("docker")
        .args(&["ps", "-q"])
        .output()
        .expect("Dockerコマンドの実行に失敗しました");

    let container_ids = parse_output(output);
    if container_ids.is_empty() {
        println!("実行中のコンテナはありません。");
    } else {
        for id in &container_ids {
            Command::new("docker")
                .args(&["stop", id])
                .status()
                .expect("コンテナ停止に失敗しました");
            println!("停止: コンテナ {}", id);
        }
    }
}

/// コンテナの一覧を表示
fn list_containers() {
    println!("--- 実行中のコンテナ ---");
    let running = get_docker_info(&["ps", "--format", "{{.ID}}\t{{.Names}}\t{{.Status}}"]);
    print_table(running, vec!["コンテナID", "名前", "状態"]);

    println!("\n--- 停止中のコンテナ ---");
    let stopped = get_docker_info(&["ps", "-a", "--filter", "status=exited", "--format", "{{.ID}}\t{{.Names}}\t{{.Status}}"]);
    print_table(stopped, vec!["コンテナID", "名前", "状態"]);
}

/// イメージの一覧を表示
fn list_images() {
    println!("--- Dockerイメージ ---");
    let images = get_docker_info(&["images", "--format", "{{.Repository}}\t{{.Tag}}\t{{.ID}}\t{{.Size}}"]);
    print_table(images, vec!["リポジトリ", "タグ", "イメージID", "サイズ"]);
}

/// ネットワークの一覧を表示
fn list_networks() {
    println!("--- Dockerネットワーク ---");
    let networks = get_docker_info(&["network", "ls", "--format", "{{.Name}}\t{{.Driver}}\t{{.Scope}}"]);
    print_table(networks, vec!["ネットワーク名", "ドライバ", "スコープ"]);
}

/// ボリュームの一覧を表示
fn list_volumes() {
    println!("--- Dockerボリューム ---");
    let volumes = get_docker_info(&["volume", "ls", "--format", "{{.Name}}\t{{.Driver}}\t{{.Scope}}"]);
    print_table(volumes, vec!["ボリューム名", "ドライバ", "スコープ"]);
}

/// 未使用のコンテナを削除
fn clean_containers() {
    println!("--- 未使用のコンテナを削除中 ---");
    Command::new("docker")
        .args(&["container", "prune", "-f"])
        .status()
        .expect("コンテナ削除に失敗しました");
    println!("未使用のコンテナを削除しました。");
}

/// 未使用のイメージを削除
fn clean_images() {
    println!("--- 未使用のイメージを削除中 ---");
    Command::new("docker")
        .args(&["image", "prune", "-a", "-f"])
        .status()
        .expect("イメージ削除に失敗しました");
    println!("未使用のイメージを削除しました。");
}

/// 未使用のボリュームを削除
fn clean_volumes() {
    println!("--- 未使用のボリュームを削除中 ---");
    Command::new("docker")
        .args(&["volume", "prune", "-f"])
        .status()
        .expect("ボリューム削除に失敗しました");
    println!("未使用のボリュームを削除しました。");
}

/// 未使用のネットワークを削除
fn clean_networks() {
    println!("--- 未使用のネットワークを削除中 ---");
    Command::new("docker")
        .args(&["network", "prune", "-f"])
        .status()
        .expect("ネットワーク削除に失敗しました");
    println!("未使用のネットワークを削除しました。");
}

/// Dockerコマンドの結果を取得
fn get_docker_info(args: &[&str]) -> Vec<String> {
    let output = Command::new("docker")
        .args(args)
        .output()
        .expect("Dockerコマンドの実行に失敗しました");
    parse_output(output)
}

/// コマンドの出力を行単位に分割
fn parse_output(output: Output) -> Vec<String> {
    str::from_utf8(&output.stdout)
        .expect("出力の解析に失敗しました")
        .lines()
        .map(|line| line.to_string())
        .collect()
}

/// 表形式で出力
fn print_table(data: Vec<String>, headers: Vec<&str>) {
    let column_widths = calculate_column_widths(&data, &headers);
    print_row(&headers, &column_widths);
    print_separator(&column_widths);
    for row in data {
        let columns: Vec<&str> = row.split('\t').collect();
        print_row(&columns, &column_widths);
    }
}

/// 各列の最大幅を計算する関数
fn calculate_column_widths(data: &[String], headers: &[&str]) -> Vec<usize> {
    let mut column_widths = headers.iter().map(|header| header.len()).collect::<Vec<usize>>();
    
    // データの各行をチェックして、最大幅を更新
    for row in data {
        let columns: Vec<&str> = row.split('\t').collect();
        for (i, column) in columns.iter().enumerate() {
            column_widths[i] = column_widths[i].max(column.len());
        }
    }

    column_widths
}

/// 1行のデータを表示する関数
fn print_row(columns: &[&str], column_widths: &[usize]) {
    for (i, column) in columns.iter().enumerate() {
        print!("{:width$} ", column, width = column_widths[i]);
    }
    println!();
}

/// 列幅に基づいて区切り線を表示する関数
fn print_separator(column_widths: &[usize]) {
    for &width in column_widths.iter() {
        print!("{}", "-".repeat(width + 2));  // 列間のパディングを追加
    }
    println!();
}