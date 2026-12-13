# Dockerクリーンアップツール

Dockerの未使用リソース（コンテナ、イメージ、ネットワーク、ボリューム）を一括で削除するCLIツールです。 <br />
リソースの一覧表示から、不要なものを効率的に削除することができます。

## 特徴
- 実行中のコンテナ、未使用リソースの一覧表示
- 未使用リソースの一括削除
- すべてのコンテナの停止
- 直感的に使用可能な日本語対応CLI

## 動作環境
- Rust 1.70以上がインストールされた環境
- Dockerがインストールされ、適切に設定されている環境

## ビルド手順
1. Rustがインストールされていない場合、以下のコマンドでRustをインストールします。

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. リポジトリをクローンします。

   ```bash
   git clone git@github.com:happy-go-lucky-life/docker-cleaner.git
   cd docker-cleaner
   ```

3. ツールをビルドします。

   ```bash
   cargo build --release
   ```

4. ビルド後、実行可能ファイルが `target/release/` ディレクトリに生成されます。

   ```bash
   ./target/release/docker-cleaner
   ```

### システム全体で利用可能にする

以下のコマンドを実行することで、ツールをシステム全体で使用可能なコマンドとしてインストールできます：

```bash
cargo install --path .
```

インストール後、どこからでも以下のようにコマンドを実行できます：

```bash
docker-cleaner list
docker-cleaner clean
```

> **注:** `cargo install` コマンドは実行ファイルを `~/.cargo/bin/` に配置します。<br />
> このディレクトリが `$PATH` に含まれていることを確認してください。<br />
> 含まれていない場合は、以下を `.bashrc` や `.zshrc` に追加してください
>
> ```bash
> export PATH="$HOME/.cargo/bin:$PATH"
> ```

## 使い方

以下のコマンドを使用して、Dockerリソースを管理できます。

### 1. Dockerリソースの一覧を表示

- 全Dockerリソースの一覧

  ```bash
  docker-cleaner list
  ```

- 実行中/停止中のコンテナを表示

  ```bash
  docker-cleaner list -r containers
  ```

- イメージを表示

  ```bash
  docker-cleaner list -r images
  ```

- ネットワークを表示

  ```bash
  docker-cleaner list -r networks
  ```

- ボリュームを表示

  ```bash
  docker-cleaner list -r volumes
  ```

### 2. 未使用リソースの削除

- すべての未使用リソースを削除

  ```bash
  docker-cleaner clean
  ```

- 未使用のコンテナを削除

  ```bash
  docker-cleaner clean -t containers
  ```

- 未使用のイメージを削除

  ```bash
  docker-cleaner clean -t images
  ```

- 未使用のボリュームを削除

  ```bash
  docker-cleaner clean -t volumes
  ```

- 未使用のネットワークを削除

  ```bash
  docker-cleaner clean -t networks
  ```

### 3. すべてのコンテナを停止

実行中のすべてのコンテナを停止します。

```bash
docker-cleaner stop-all
```

### 4. すべてのリソースを一括削除

すべてのコンテナを停止後、未使用のコンテナ、イメージ、ボリューム、ネットワークを削除します。

```bash
docker-cleaner clean-all
```

## 注意事項
- `clean` や `clean-all` コマンドを使用すると、復元できない削除が行われます。
- 必要なデータがないことを確認してから実行してください。

## Note

A short note added to try a pull request from a fork.
