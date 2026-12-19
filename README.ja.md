# TACTIL — 触覚出力レイヤー: 点字フォーマット (BRF、Unicode)、点字ディスプレイ、点字プリンター、タッチスクリーンの振動に対応。翻訳には louis-rs を使用します。

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · **日本語** · [한국어](README.ko.md) · [中文](README.zh.md)

バージョン: 0.1.0-alpha.1 · 最終更新: 2026-11-22

🌐 https://tactil.chiuta.ro

## ステータス

初期のスケルトン (プレアルファ) の段階です。ワークスペースはビルドでき、テストは CI で通っています。計画しているすべての機能は、`docs/issues/` にあるオープンなタスクです。

## 予定している範囲

- 6点・8点の点字セル。すべての BRF 文字を点の組み合わせに対応させ、表にまとめます。
- ページレイアウト: 1行あたりのセル数、1ページあたりの行数、そしてセルのグループを決して分割しない折り返し。
- 改ページ (フォームフィード) と変更可能な行末に対応した BRF ライターと、PEF (Portable Embosser Format) ライター。
- オプションのバックエンド: `louis-rs` によるテキストからセルへの変換と、BRLTTY/BrlAPI による点字ディスプレイへの出力。
- タッチスクリーンの振動タイミングモデル (ATINGERE のコア) と、ラスター画像からの触覚グラフィックス。

これらはまだ何も実装されていません。各項目は `docs/issues/` にあるオープンなタスクです。

## ビルドとテスト

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## コントリビュート

`CONTRIBUTING.md` を読み、`docs/issues/` から `good first issue` というラベルの付いたタスクを選んで、プルリクエストを開いてください。小さすぎる貢献はありません。表の1行、テスト、翻訳も立派な貢献です。

## 独立した実装

公開されている仕様書と教科書をもとに書かれており、第三者のソースコードは一切コピーしていません (`CLEANROOM.md` を参照)。

<!-- fff:quality:start -->
## 品質とセキュリティ

**Lighthouse** (2026-12-18; v12.8.2; モバイルエミュレーション、圧縮なしのローカルサーバー): パフォーマンス 97 · アクセシビリティ 100 · ベストプラクティス 100 · SEO 92。

スコアは圧縮なしのローカルサーバーで測定したものです。他のホストでは結果が異なる場合があります。

**リアルタイム品質ページ:** ページのアドレスに `?calitate` を付ける (または末尾に `#calitate` を付ける) と、リング状のスコア表示、お使いのブラウザで測定したパフォーマンスチェック、セキュリティチェック (HTTPS、Content-Security-Policy、クッキー、サードパーティのホストなど) を確認できます。

- **Content-Security-Policy:** このページはスクリプトに対して厳格なポリシーを宣言しており、`unsafe-inline` も `unsafe-eval` も許可していません。
- **外部接続の宣言なし:** このページは外部ホストへの接続を宣言していません (egress: none)。
- **脆弱性の報告:** `SECURITY.md` を参照してください。
- **依存関係の更新:** Dependabot が有効です (`.github/dependabot.yml`)。

最新のチェック (フォーマット、リント、テスト、依存関係の監査) の詳細は、メインの README に記載されています。
<!-- fff:quality:end -->

## ライセンス

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## サポート

Trade-free: トラッキングも広告もありません。役に立つと思っていただけたら、作者を支援できます: https://buymeacoffee.com/echo.of.the.strings
