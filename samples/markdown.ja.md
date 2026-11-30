# Markdown プレビューのデモ

これは **太字** と *斜体* と `inline code`、そして [リンク](https://example.com) の例です。

## リスト

- 箇条書き1
- 箇条書き2
  - ネスト
1. 番号付き1
2. 番号付き2

## 引用とコード

> 引用ブロック。lightline 的な軽量プレビューでも装飾が効くことを確認する。

```rust
fn main() {
    let msg = "syntect ハイライトが効くはず";
    println!("{msg}");
}
```

## 表

| 種別 | ライブラリ | 依存 |
|------|------------|------|
| md   | konoma（ブロックモデル） | pulldown-cmark |
| 図   | konoma（自作レンダラ） | fontdb |

### 表のインライン装飾・整列・エスケープ

`:---:`=中央 / `---:`=右寄せ、セル内の装飾記法、`\|`=リテラルの縦棒。

| 左寄せ | 中央 | 右寄せ |
|:-------|:----:|-------:|
| **太字** | *斜体* | `code` |
| ~~打消し~~ | a \| b | 123 |

### HTML の表

HTML で書かれた `<table>` も本物の表として描かれる。README がこの形を使うのは、GFM の `|` 表では
画像の行の下にキャプションの行を置けないため。整列はセル単位（`align="center"`）で読み、`<th>` の行は
ヘッダになり、セル内の `<b>`/`<i>`/`<code>`/`<a>` も装飾される。

<table>
  <tr>
    <th>工程</th>
    <th align="center">出力</th>
  </tr>
  <tr>
    <td><b>ブロックモデル</b></td>
    <td align="center">装飾つきスパン</td>
  </tr>
  <tr>
    <td><code>konoma（mermaid）</code></td>
    <td align="center">SVG を実ピクセルに</td>
  </tr>
</table>

未対応: `colspan`/`rowspan`・入れ子の `<table>`。**セルの外に文字がある表**（`<caption>` や
地の文）は表にせず素の HTML のまま描く＝その文字が失われないようにするため。

### 表のセルの中の画像

セルは画像を持てる。`🖼 alt` のラベルではなく**実ピクセル**で描かれる。GFM の表では:

| 形式 | サンプル |
|------|----------|
| JPEG | ![ラスタのサンプル](sample.jpg) |
| SVG  | ![ベクタのサンプル](sample.svg) |

HTML の表では、README 自身が使っているスクリーンショットのグリッド — 上に画像、下にキャプションの行:

<table>
  <tr>
    <td><img src="sample.jpg" alt="ラスタのサンプル"></td>
    <td><img src="sample.svg" alt="ベクタのサンプル"></td>
  </tr>
  <tr>
    <td align="center"><b>JPEG</b> — デコードして実ピクセルに</td>
    <td align="center"><b>SVG</b> — resvg でラスタライズ</td>
  </tr>
</table>

行の高さはその行で一番背の高い画像に合わせて伸びる。画像とテキストが同居するセルは、画像が上・
テキストが下に積まれる。描けないもの（ファイルが無い・取得中・画像プロトコルの無い端末）は
`🖼 alt` のラベルのまま。

## 水平線とタスクリスト

水平線（`---`）は全幅の罫線になる:

---

- [ ] 未完了タスク（Nerd Font のチェックボックスアイコンで表示。`ui.icons = false` なら `[ ]`）
- [x] 完了タスク（同・チェック済みアイコン。`ui.icons = false` なら `[x]`）

チェックボックスは操作できる: `Tab` でフォーカス（リンクと同じ巡回）→ `Enter` で
トグル＝このファイルに書き戻る。`[ui] md_task_states` で `[" ", "/", "x"]` のような
カスタム状態の巡回もできる（`[/]` のままブラケット表示）。箇条書き項目の先頭では、
`[/]: url` の定義があってもチェックボックスになる（そこをリンクにするなら `[/][]`）。

## HTML ブロック

`<details>` は折りたたみセクションになる: `▸`/`▾` のマーカー付きで、`Tab` で要約行に
フォーカス → `Enter` で開閉。既定は GitHub と同じく `open` 属性を尊重
（`[ui] md_details` で常時開閉も選べる）。

<details>
<summary>閉じた details（クリックで開く相当・Tab→Enter で開く）</summary>
中身は Markdown として描画される。**太字**やリストも効く:

- 折りたたみの中の項目
- もう一つの項目
</details>

<details open>
<summary>open 属性つき details（最初から開いている）</summary>
`<details open>` は既定（`md_details = "auto"`）で最初から展開表示される。
</details>

<!-- この HTML コメントは表示されない -->

## アラート（GitHub 形式）

`> [!TYPE]` の引用は、色付きコールアウト箱（アイコン＋ラベル）で描かれる（`[ui] md_alerts`）。

> [!NOTE]
> 補足情報。裸 URL も自動リンク化される: https://github.com/LESIM-Co-Ltd/konoma

> [!TIP] 独自タイトル
> ヒント。本文の中では **装飾** も [リンク](images.md) も普通に効く。

> [!WARNING]
> 5種類 — NOTE / TIP / IMPORTANT / WARNING / CAUTION（別名も一部対応）。

## 自動リンクと絵文字

裸の URL・メールは自動でリンクになる（`[ui] md_autolink`）: https://example.com や www.rust-lang.org 、
メール foo@example.com 。ショートコード絵文字も変換される（`[ui] md_emoji`）: :rocket: :sparkles: :+1: 。
どちらも `インラインコード` や コードブロック内ではそのまま（GitHub と同じ）。

## ページ内リンク・脚注・インライン HTML

見出しへのリンクはその位置までスクロールする（既定 ON）: [Mermaid の節へ](#mermaidmd-内フェンス図に合成)。
（GitHub と同じ slug 規則。CJK 見出しもアンカーになる。）

脚注（`[ui] md_footnotes`）: 参照は上付き番号になり[^demo]、定義は末尾の脚注節にまとまる。

インライン HTML（`[ui] md_inline_html`）: <kbd>Ctrl</kbd>+<kbd>C</kbd> でコピー、H<sub>2</sub>O、
x<sup>2</sup>、<del>非推奨</del> は打消し線。<br>で改行も効く。

[^demo]: これが脚注の定義。文書のどこに書いてもよい。

## 画像（インライン表示）

行単位（画像だけの行）の `![alt](path)` は、文書の流れの中に**実ピクセルで**描画される
（kitty graphics）。画像はテキストと一緒にスクロールする。ローカル画像もリモート
（`http(s)://`）画像も表示でき、リモートは裏で取得して届くまで「loading」行を出す。

![konoma のサンプル画像](sample.png)

リモート画像・SVG バッジ・取得失敗時のテキスト降格まで含む網羅デモは
[`images.md`](images.md) にある。

## Mermaid（md 内フェンス→図に合成）

```mermaid
graph TD
  A[ツリー] -->|Enter| B{種別解決}
  B -->|.md| C[ブロックモデルレンダラ]
  B -->|mermaid fence| D[SVG → 実ピクセル]
  C --> E[全画面プレビュー]
  D --> E
```

## 数式（LaTeX → 画像）

インライン数式 $E = mc^2$ や $H_2O$ は、通常の Markdown と同じく**文中**に画像で描かれる
（`[ui] math`）。幅が広すぎる式は利用可能幅まで縮めて文中に置く（持ち上がらない）。
ディスプレイ数式は中央寄せ:

$$
\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}
$$

通貨（`$5` や `$10`）・コード内の `` `$x$` ``・エスケープ `\$` は数式と誤認しない。
RaTeX（純 Rust・KaTeX 品質）でラスタライズするのでブラウザも Node も要らない。
`math = "text"` にすると生の LaTeX テキストのまま表示する。

終わり。長い段落の折返し確認用にダミーテキストを続けます。あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん。
