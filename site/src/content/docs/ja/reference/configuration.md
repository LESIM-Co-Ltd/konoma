---
title: 設定リファレンス
description: konoma の全オプション — [ui]・配色・プレビュールール・エディタ・git・キーバインドのモデル。
sidebar:
  order: 1
---

konoma は 1 つの TOML ファイルを読みます:

```
~/.config/konoma/config.toml
```

すべて任意です — **設定ファイルが無くても動きます**。ファイルが無い/壊れていても
起動は失敗せず、以下の既定値へフォールバックします(不正な値はキー単位で既定へ)。
全キーにコメント付きの実例が
[`config.example.toml`](https://github.com/LESIM-Co-Ltd/konoma/blob/main/config.example.toml)
にあります(英語)。日本語コメント版は
[`config.example.ja.toml`](https://github.com/LESIM-Co-Ltd/konoma/blob/main/config.example.ja.toml)
です。出発点としてコピーしてください:

```sh
mkdir -p ~/.config/konoma
cp config.example.toml ~/.config/konoma/config.toml
```

## クイックスタート

```toml
[ui]
lang = "jp"                 # UI 言語("auto" は OS に追従)
wrap = false                # 折返しなし。長い行は h/l で横スクロール
line_numbers = true
details = ["size", "modified"]

[ui.theme]
bg = "#282c34"

[plugins.video]
enabled = false             # 動画のサムネイルを出さない

[keys.global]
"I" = "tab_new_after"       # 昔のキーを戻す(新規タブは今は `t`)
```

## `[ui]` — 見た目とふるまい

| キー | 既定 | 説明 |
|---|---|---|
| `show_hidden` | `false` | 起動時から隠しファイルを表示(実行時は `.` で切替)。 |
| `tabbar` | `"auto"` | タブバー表示: `"always"` / `"auto"`(2枚以上のときだけ) / `"hidden"`。 |
| `icons` | `true` | ツリー・Markdown リンク・チェックボックスの Nerd Font アイコン。Nerd Font が無い端末では `false` に — プレーン記号にフォールバックします(豆腐は出ません)。 |
| `wrap` | `true` | テキストプレビューの折返し。`false` = 折返さず横スクロール(`h`/`l`・`0`/`$`)。実行時は `,` メニュー(`w`)で切替。 |
| `line_numbers` | `false` | コード/テキストプレビューの行番号ガター。 |
| `git_gutter` | `true` | 未コミット変更ファイルのプレビューにエディタ風の変更ガター(緑=追加/青=変更/赤=削除)。装飾 Markdown プレビューにも付く。 |
| `tab_width` | `4` | プレビューのタブ幅(`0` で生タブのまま)。 |
| `syntax_highlight` | `true` | コードのシンタックスハイライト(`false` = 素のテキスト・最速)。 `[plugins.code] syntax_highlight` でも設定でき、そちらが勝つ。 |
| `preview_loading` | `"indicator"` | 重いコードの初回表示: `"indicator"`(ロード表示) / `"progressive"`(先に素のテキスト、色は後から)。 |
| `path_style` | `"relative"` | タイトルのパス表示: `"relative"` / `"home"`(`~/...`) / `"full"`。実行時は `,` メニュー(`p`)で巡回。 |
| `keys` | `"vim"` | プレビューのページ送り流儀: `"vim"`(`Ctrl-f/b`・`Ctrl-d/u`) / `"less"`(`f`/`b`・`d`/`u`。`Space` は操作メニューのまま)。 |
| `lang` | `"auto"` | UI と `konoma plugin` のメッセージの言語: `"auto"`(OS の言語) / `"en"` / `"jp"`。コマンドの使い方は本体の `--help` と同じく英語です。Cargo の出力とシステム由来の診断は元の文言を表示します。 |
| `statusbar` | `"split"` | ステータス表示の配置: `"split"`(上=コンテキスト・下=ヒント) / `"bottom"` / `"top"`。 |
| `image_render_scale` | `1.0` | 画像表示のスケール(0.1〜1.0)。小さいほど端末への転送ピクセルが減り速い(表示も小さい)。 |
| `svg_max_px` | `800` | SVG ラスタライズの最大辺(px)。大きいほど精細だが重い。 `[plugins.svg] max_px` でも設定でき、そちらが勝つ。 |
| `details` | `[]` | ツリー各行のメタデータ列(順序どおり)。`"size"` `"modified"` `"perm"` `"type"` `"items"`(ディレクトリ内件数)。 |
| `graph_max_branches` | `12` | コミットグラフ(`p`、続けて `Tab` でグラフへ)のグラフを開いたときに自動で選ぶブランチ数の上限(選択パネル `b` で手動で足したブランチはこれを超えられます)。`0` = 無制限。実行時はグラフ内 `b` で切替。 今は `[plugins.git]` / `[plugins.jj]` の `graph_max_branches` でも設定でき、そちらが勝ちます。この名前も読まれます。 |
| `graph_base_branches` | `[]` | 基準ブランチの候補(優先順)。例 `["main", "develop"]`。グラフでは最初に存在するものが基準(レーン0固定)になり、配列順が表示優先順になります。ワークツリーの差分(`p` `w` → `d`)ではこれらを候補として扱い、**そのワークツリーと共通祖先が最も新しいもの**を選ぶので、配列順は同点時の優先順だけに効きます。 今は `[plugins.git]` / `[plugins.jj]` の `graph_base_branches` でも設定でき、そちらが勝ちます。この名前も読まれます。 |
| `commit_meta_align` | `"right"` | log/グラフの author・日付: `"right"`(右端の揃った列) / `"inline"`(件名の直後)。 今は `[plugins.git]` / `[plugins.jj]` の `commit_meta_align` でも設定でき、そちらが勝ちます。この名前も読まれます。 |
| `confirm_quit` | `true` | 終了前に確認(`q`/`y`/`Enter`=終了・`n`/`Esc`=取消・`qq` で素早く)。`false` = 即終了。 |
| `confirm_jj_sync` | `true` | jj の変更画面で `s` を押して jj に作業コピーを取り込ませる前に確認する。konoma が jj リポジトリに書き込むのはここだけで、しかも指示されたときのみ。konoma 自身では気づけない「更新時刻が変わらないまま中身が変わった」ファイルのための逃げ道。`false` = 確認なしで取り込む。 今は `[plugins.jj] confirm_sync` で、そちらが勝ちます。この名前も読まれます。 |
| `confirm_bookmark_overwrite` | `true` | ブックマーク(`m`)が既存の**別のパス**を上書きするときに確認(`y`/`Enter`=上書き・`n`/`Esc`=取消)。同じパスの再登録・未使用キーは確認なし。`false` = 確認なしで即上書き。 |
| `csv_rainbow` | `true` | CSV/TSV テーブルの列レインボー。`false` = 単色(整列・セル移動はそのまま)。 `[plugins.csv] rainbow`(と、それに従う `[plugins.spreadsheet] rainbow`)でも設定でき、そちらが勝つ。 |
| `filter_mode` | `"fuzzy"` | `/` のツリー絞り込みの照合方法。`"fuzzy"` = 飛び石一致をスコア順に並べる(fzf 流・空白区切りの語は AND)、`"substring"` = 従来の単純な部分一致。どちらも大文字小文字は無視。 |
| `follow_view` | `"diff"` | フォローモード(`F`)がジャンプ先をどう開くか: `"diff"`(**フォロー開始時点からの**全画面 diff — 開始前からあった未コミット変更は隠れる。diff 内で `,` メニューを開き `f` でフル git diff に切替え可能) / `"file"`(通常プレビューで最初の変更ハンクへスクロール)。diff の無いファイルとメディアは常に `"file"` 相当。 |
| `diff_view` | `"rendered"` | 全画面 diff のどの表現を開いた時に見せるか。`"rendered"` は Markdown ファイルの diff を装飾ブロックで描く — 削除は赤/dim、追加は緑、変更後は琥珀 — なので編集の「何が消えたか」が最終結果だけでなく見える(Markdown 以外のファイルはブロック単位の diff が無いので `"source"` に丸める)。**変更された画像/PDF では `"rendered"` が並べて表示そのもの**(レイアウトは下の `[git] media_diff` で決まる) — この 2 種にはテキストの `"source"` が無い。SVG は画像であり本文でもあるので 3 表現とも持つ: `"source"` は生マークアップの diff、`"rendered"` は並べて表示。`"source"`(それ以外)は従来の unified/split diff。`"preview"` はそのファイルの通常プレビュー(画像/PDF なら変更後の版のみ・重ね表示なし)。行単位でも並べても比較できない種別(動画・アーカイブ等)は 1 行のサイズ/バイト差の要約になる(変更があるのに誤って「変更なし」と出ていた旧挙動の修正)。`R` キーで、対象ファイルが持つ表現だけを巡回する(素のテキストファイル: `"source"` ⇄ `"preview"` のみ・要約のみの非テキスト: 表現が無く、ヒントも出ない)。不明な値は `"rendered"` にフォールバック。 |
| `busy_indicator` | `true` | バックグラウンド処理(git 無視ファイルスキャン・メディア読込・ハイライト準備・画像取得)の実行中だけ、右上にスピナーとジョブ名を表示。アイドル時は何も出ず負荷もゼロ。**実行中のファイル操作**(コピー/移動/複製/削除とその `N/M` 進捗)だけは、この設定に関わらず常に表示する — 裏の家事ではなく、待っているものそのものなので。 |
| `mermaid` | `"image"` | mermaid 図の描画方法。`"image"` は純 Rust でプロセス内ラスタライズ(mermaid.js 品質・ブラウザ/Node 不要): 単体 `.mmd` は全画面(ズームはズーム率に合わせて再ラスタライズ=拡大してもシャープ)、Markdown 内の ```mermaid フェンスはインライン表示(`Tab` でフォーカス=シアンの枠+図全体へ自動スクロール。`+`/`-`=**その場ズーム**(レイアウト不変)・ズーム中 `hjkl`=パン・`=`=フィット・`Enter`=全画面・`q`=戻る)。`"text"` は従来の Unicode 罫線描画。未対応の図・描画失敗・画像非対応端末は自動でテキストに降格。 `[plugins.mermaid] mode` でも設定でき、そちらが勝つ。 |
| `mermaid_theme` | `"dark"` | 画像モードの図の配色テーマ: `"dark"`・`"light"`・`"classic"`(mermaid.js 既定)・`"forest"`・`"neutral"`。背景は常に透過(端末背景に馴染む)。`mermaid_routing = "konoma-orthogonal"` のときは無効(このモードは常に konoma 独自の設計配色を使う)。 `[plugins.mermaid] theme` でも設定可。 |
| `mermaid_curve` | `"basis"` | flowchart の辺の線の形 — mermaid の `flowchart.curve`(mermaid で最も要望の多い flowchart 機能=スプラインでなく直線・直角の線、mermaid-js#2817 / #2549)。mermaid 自身が持つ曲線名 13 種すべてに対応済み。未知の値は `"basis"` にフォールバックする。`"basis"`(既定)は滑らかなスプラインで、この設定を変えない限り見え方は変わらない。`"linear"` は経由点を直線で結ぶ。`"step"`・`"stepBefore"`・`"stepAfter"` は直角の線で、角の位置(中間点/先に垂直/先に水平)が異なる。`"natural"`・`"cardinal"`・`"catmullRom"` は経由点をすべて通る滑らかなスプライン。`"monotoneX"`・`"monotoneY"` は経由点を行き過ぎない滑らかなスプラインで、指定した軸方向。`"bumpX"`・`"bumpY"` は経由点どうしを指定した軸方向の S 字カーブで結ぶ。`"rounded"` は直線区間＋角だけ小さく丸める形(mermaid 独自の曲線・d3-shape 由来ではない)。曲線の指定は 3 段階(弱い順): この設定 < 図側の `%%{init: {"flowchart": {"curve": "..."}}}%%` ディレクティブ < 特定の辺だけを指す `linkStyle <n> interpolate <curve>`。この設定を読むのは flowchart 自身の辺だけ。 `[plugins.mermaid] curve` でも設定可。 |
| `mermaid_routing` | `"splines"` | flowchart の辺の**配線方法** — konoma 独自の拡張。上の `mermaid_curve`(線の"形"だけを決める)とは独立。`"splines"`(既定)は従来の mermaid のレイアウトで、辺は図自身の曲線(`mermaid_curve`)に従う。この設定を変えない限り見え方は変わらない。`"konoma-orthogonal"` は konoma 独自の直交配線ルータ(flowchart と stateDiagram-v2・他の図種には影響しない)。すべての辺は 90° でのみ曲がり、角は鋭角(半径0)、ノード・サブグラフ枠へは常に垂直に入射する(斜めに刺さらない)。判定ノード(`{}`)は菱形でなく面取り矩形(角を6px面取り)で描かれ、すべての辺が平坦な面に着地する。同じ辺に複数本つく場合は16px間隔のポートへ等分配し、足りなければその軸方向へノードを拡大する。隣接ランク間の直進辺は共通の中心線に整列する=曲げ0の完全な直線レーン。辺どうしが交差する箇所では、上を跨ぐ側(戻り辺・補助辺)に12pxの隙間が開き、線の上下関係が一目でわかる。戻り辺・補助辺は図の外周レーン(全要素の16px外側・複数本は8pxずつずらす)を回る。ラベルは線上のプレートに乗り、その区間はラベル幅+余白の最低長を確保する(足りなければランク間隔が自動で広がる)。矢尻は辺自身の色(`linkStyle`/`classDef` 適用後)で塗られ、先端はノード枠の1px手前で止まる。名前の由来は ELK の `edgeRouting: ORTHOGONAL` と Graphviz の `splines=ortho`。`konoma-` 接頭辞は konoma 独自仕様の値であることの印で、将来 mermaid 本家が "orthogonal" を定義しても衝突しない。このモードでは `mermaid_curve` は無効。このモードは konoma 独自の設計配色・スタイル(ダークなノード塗り+角丸+細い枠線・破線のサブグラフ枠・classDef/style の色をノード枠/辺/矢尻/ラベルへ一貫適用)にも自動で切り替わり、`mermaid_theme` はここでは無効。未知の値は `"splines"` にフォールバックする。 `[plugins.mermaid] routing` でも設定可。 |
| `mermaid_rows` | `24` | Markdown 内インライン mermaid 図の表示高さの**上限**(行数)。図は本文と同じ文字の大きさになる自然なサイズで表示され、**拡大はしない**(小さい図は小さいまま)。自然サイズがこの上限や本文幅を超えるときだけ、縦横比を保って縮小する。ベクタ由来なのでズーム時は必要密度へ自動再ラスタライズされシャープなまま(表示サイズ自体は変わらない)。初期表示は**ビューポートにもフィット**=窓がこの上限より低いときはさらに全体が見える高さへ縮む。0/不正値は既定に戻る。 `[plugins.mermaid] rows` でも設定可。 |
| `math` | `"image"` | LaTeX 数式の描画方法。`"image"`(既定)は `$…$` / `$$…$$` を RaTeX(純 Rust・KaTeX 品質・ブラウザ/Node 不要)でプロセス内ラスタライズしインライン画像で表示(インライン数式は常に通常の Markdown と同じく文中に置く＝表のセル・見出し・強調・引用の中も同じ・幅が広すぎる式は利用可能幅まで縮める・持ち上げない・リンクの文字の中の数式はそのまま・ディスプレイ数式は中央寄せ)。`"text"` は生 LaTeX を素テキストのまま。画像非対応端末・描画失敗は自動で生 LaTeX へ降格。 `[plugins.math] mode` でも設定でき、そちらが勝つ。 |
| `math_color` | `"#d0d0d0"` | 画像モード数式のグリフ色。RaTeX は数式を純黒で塗るため、ダーク端末では不可視。konoma はダーク端末前提なので、透過背景の上にこの色で塗り替える(端末背景が透ける=mermaid と同じ)。ライト端末では暗い色(例 `"#202020"`)を指定する。usvg が解釈する色(`#hex`・`rgb(…)`・CSS 色名)を受け付け、不明な値や完全透過はタイプミスでも数式を空白にせず既定へフォールバックする。 `[plugins.math] color` でも設定でき、そちらが勝つ。 |
| `restore_tabs` | `true` | **起動ディレクトリ毎**に前回のタブ構成(各タブの root・ツリーカーソル・プレビュー)を保存し、同じディレクトリでの次回起動時に復元。保存はタブの開閉/切替と終了時、保存先は `~/.config/konoma/sessions/`。`false` で常にまっさらに起動(読みも書きもしない)。 |
| `restore_single_tab` | `true` | `restore_tabs` が有効なときのみ意味を持つ: タブが1枚だけのセッションも保存/復元するか。`false` にすると単一タブのセッションは保存しない — 1枚だけの状態で終了するとそのディレクトリのセッションファイルが削除され、次回はまっさらに起動する(2枚以上のタブがあるセッションは引き続き保存/復元される)。 |
| `tree_cursor` | `"origin"` | 親ディレクトリへ移動した(`h`)あと、カーソルがどこに乗るか。`"origin"` は出てきたディレクトリの行に乗る(プレビューから `q` で戻る時と同じ発想=出てきた場所へ戻る。先頭ではない)。`"top"` は従来どおり常に先頭の行(旧来の挙動)。未知の値は `"origin"` として扱う。出てきたディレクトリが親の一覧に無い場合(隠しディレクトリで `show_hidden=false` 等)は先頭にフォールバックする。ディレクトリへ下りる(`l`)方は常に先頭から始まる(下りる先には「戻る場所」が無いため)、これは変わらない。 |
| `md_task_states` | `[" ", "x"]` | Markdown チェックボックスで `Enter` が巡回する状態(順序どおり・各要素1文字)。例 `[" ", "/", "x"]` で Obsidian 流の作業中状態(`[/]` 表示)。箇条書き項目の先頭の、設定した独自の状態＋空白か行末は、`[/]: url` のような参照定義があっても常にチェックボックス（そこをリンクにするなら `[/][]` と書く）。不正な設定は既定へ。 |
| `md_autolink` | `true` | Markdown プレビューで裸の URL・メールを自動リンク化(GFM autolink・GitHub と同じ)。素の `https://…` / `www.…` / `foo@bar.com` がフォーカス可能なリンクに(`Tab` で移動・`Enter` で開く)。コード span / コードフェンス内はリンク化しない。`false` で素テキストのまま。 |
| `md_alerts` | `true` | GitHub 形式のアラートを色付きコールアウト箱(アイコン+ラベル)で描く(素の引用でなく)。マーカー(大小無視+一般的な別名): `> [!NOTE]` / `[!TIP]` / `[!IMPORTANT]` / `[!WARNING]` / `[!CAUTION]`。`false` で通常の引用(マーカーはそのまま)。 |
| `md_emoji` | `true` | Markdown プレビューで `:shortcode:` 絵文字を実 Unicode に変換(GitHub と同じ・`:rocket:` → 🚀)。Unicode を持たない GitHub 独自ショートコード(`:shipit:` 等)とコード内はそのまま。絵文字幅が桁揃えを崩す場合は `false`。 |
| `md_frontmatter` | `true` | 先頭の YAML front matter(`---` … `---` が文書の最初)を認識し、罫線+生YAML でなくコンパクトな dim メタデータ block として表示。`false` なら通常の Markdown として描く。 |
| `md_footnotes` | `true` | GFM 脚注を描く: `text[^1]` の参照は上付き番号になり、`[^1]: …` の定義は末尾の番号付き脚注節にまとまる。`false` ならリテラル表示。 |
| `md_inline_html` | `true` | Markdown エンジンが剥がす一般的なインライン HTML を描く: `<del>`/`<s>`/`<strike>`=打消し線・`<kbd>`=インラインコードのキーキャップ・`<sup>`/`<sub>`=Unicode(対応する文字のみ)・`<br>`=ハード改行。(`<mark>`/`<ins>` はどちらでもテキストのみ。)`false` なら全タグを剥がす。 |
| `md_details` | `"auto"` | `<details>` の初期表示。`"auto"` は GitHub と同じく open 属性を尊重(`<details>` 折りたたみ / `<details open>` 展開)・`"open"` 常に展開・`"closed"` 常に折りたたみ。いずれも `Tab` で `<summary>` にフォーカス→`Enter` でトグル。 |
| `md_table_align` | `"left"` | Markdown プレビューで**表の箱**をどこに置くか: `"left"`(左端から罫線が始まる)・`"center"`・`"right"`。GFM のパイプ表も HTML の `<table>` も箱ごと動き、セル内の画像も一緒に動く。**セルの中の整列は変えない**(列の `:---:` や HTML の `align=` がそのまま支配する)。プレビュー幅以上の表は左寄せのまま。 |
| `md_image_align` | `"center"` | Markdown プレビューで**ブロック画像**をどこに置くか: `"left"`・`"center"`・`"right"`。単独の `![alt](url)`・バッジの並び・mermaid フェンスの図(キャプションとフォーカス枠も追従)が対象。**表のセル内の画像**(セル自身の整列が支配)と**数式**(display の中央寄せは組版の約束事)は対象外。プレビュー幅以上の画像は左寄せのまま。 |

## `[ui.sort]` — ツリーの既定並び順

| キー | 既定 | 説明 |
|---|---|---|
| `key` | `"name"` | 並び替え基準: `"name"` / `"size"` / `"modified"` / `"ext"`。 |
| `reverse` | `false` | 降順にする。 |
| `dirs_first` | `true` | ディレクトリを先頭にまとめる。 |

実行時はツリーの `,` メニュー(`n`/`s`/`m`/`e`・`r`=昇降・`.`=フォルダ先頭)で変更できます。

## `[ui.theme]` — 配色

色は `"#rrggbb"`・色名(`"black"`・`"lightblue"` …)・端末インデックス(`"8"`)・
`"none"` で指定します。

| キー | 既定 | 説明 |
|---|---|---|
| `bg` | `"none"` | アプリ背景。`"none"` は端末の既定背景のまま(透過設定も活きます)。 |
| `code_bg` | `"#2b303b"` | Markdown コード(インライン+ブロック)の背景帯。`"none"` で無し。 |
| `code_label_align` | `"right"` | コードブロックの言語バッジ位置: `"right"` / `"left"`。 |
| `code_label_bg` | `"auto"` | 言語バッジ背景: `"auto"`(`code_bg` を明るく) / `"none"` / 任意の色。 |
| `code_theme` | `"TwoDark"` | ハイライトテーマ(コードと md フェンス共通)。他に `"OneHalfDark"` `"Dracula"` `"Nord"` `"gruvbox-dark"` `"Catppuccin Mocha"` `"Monokai Extended"` `"Solarized (dark)"` `"GitHub"` など。区切り/大小文字は無視・不明名は TwoDark。 |

## `[[preview.rules]]` — ファイル種別ごとの表示方法

konoma の中核モデル: **フォーマット→ビューアを TOML で宣言**します。ルールは上から
評価され、最初にマッチしたものが使われます。`glob`(ファイル名・大文字小文字無視)か
`mime`(内容判定・例 `"image/*"`)でマッチし、内蔵レンダラか外部コマンドで描画します。

> **注意:** `[[preview.rules]]` は先に評価され、どれにもマッチしないファイルは**標準プラグイン**
> (markdown・mermaid・svg・image・csv・spreadsheet・document・presentation・archive・code・video・pdf)
> の既定の割り当てへ進みます。つまり1件書いても既定に**加わる**だけで、置き換えません。
> `konoma --plugins` で全割り当て(自分のルールが先)を一覧でき、標準プラグインを止めるには
> `[plugins.<id>] enabled = false`(下)を使います。
> 古い `builtin = "tsv"` はタブ区切りの CSV ビューアとして、`builtin = "document"` は拡張子に応じて Word または
> プレゼンのビューアとして読まれます。

内蔵レンダラ(`builtin = "..."`):

| 名前 | 描画するもの |
|---|---|
| `markdown` | 装飾 Markdown(見出し・表・リンク・チェックボックス・インライン画像・```` ```mermaid ```` フェンスは図に)。 |
| `mermaid` | 単体 `.mmd`/`.mermaid` を図として表示。既定は実画像(純 Rust・全画面ズーム/パン)。`[ui] mermaid = "text"` で Unicode 罫線図に切替。 |
| `image` | 端末のグラフィックプロトコルで全画面表示(ズーム/パン・GIF は自動アニメ)。 |
| `svg` | プロセス内でラスタライズ(resvg・純 Rust)して画像表示。 |
| `video` | 代表フレーム1枚をサムネイル表示。**`.mp4`/`.m4v`/`.mov` と `.mkv`/`.webm` の H.264 と HEVC は純 Rust でデコード=外部ツール不要**(HEVC=iPhone の既定録画形式)。それ以外(VP9・AV1・旧世代コーデック・`.avi` コンテナ、および稀なプロファイル=H.264 の 10bit/4:2:2/4:4:4/モノクロ、Main/Main 10 4:2:0 以外の HEVC)は `ffmpegthumbnailer`/`ffmpeg` があれば使い、無ければヒント表示。いずれも端末内再生はしないので、再生したい場合は `command` で `mpv` へ。 |
| `pdf` | 純 Rust(`hayro`)でネイティブにラスタライズ(外部ツール不要・1ページずつ) — `J`/`K` で任意のページへ。macOS に限り、hayro が描画できない PDF(暗号化・破損など)は OS 同梱の `qlmanage`/`sips`(常在・導入不要)へフォールバックしますが、これらは**1ページ目**しか出せません。 |
| `csv` / `tsv` | 列レインボー+セルカーソルの整列テーブル(`hjkl` 移動・`y →` でコピー)。 |
| `archive` | `.zip`/`.tar`/`.tar.gz`/`.tgz` のエントリ(名前 / サイズ / 更新日時)を CSV/TSV と同じ整列テーブルで一覧表示 — メタデータのみで**展開はしません**(`hjkl` / `y →` c/r/C も同様に効きます)。 |
| `spreadsheet` | `.xlsx`/`.xlsm`/`.xltx`/`.xltm`/`.xlsb`/`.xls`/`.ods` を CSV と同じ表レンダラで表示(純 Rust・外部ツール不要)。各セルは Excel の表示書式どおり(桁区切り・%・通貨・日付・時刻・和暦)で、列見出し A,B,C… と行番号つき。Excel で非表示にした行・列やフィルタで隠した行も表示します(非表示の「シート」は出さない)。`J`/`K` でシート切替(表示シートが 2 枚以上の時だけ。シートを移るとカーソルは A1 に戻る)。数式は計算せず、マクロも実行しない(`.ods` の数式は Excel の表記で表示・Excel 365 のエラー値 `#SPILL!` などはそのまま表示・ピボットテーブルは Excel が保存した値を表示し再計算しない)。`Enter` のセル詳細は表示文字列・生の値・型・数式・書式。`/` 検索は表示中のシートだけが対象(ヒットは最大 5,000 件で、打ち切ると表示が `[1/5000+]` になる)、セルの表示文字列は 1,024 文字で切る。10 万行・400 万セル・文字 128 MiB を超えるシートは先頭だけを表示し `(打ち切り)` と示す(読むのは表示中のシートだけ・`J`/`K` で次のシートを裏で読む)。パスワード付き・大きすぎる(ファイル 256 MiB 超・展開後 1 GiB 超・zip エントリ 10,000 超・シート 4,096 超・XML の入れ子 256 超・シート同士が同じ記録を共有する `.xls`・安全に開けないほど大きい `.ods`/`.xls`)・壊れたファイルは理由を表示。結合セルは左上のセルにだけ値が入る。 |
| `document` | `.docx`/`.docm`/`.dotx`/`.dotm`/`.odt`/`.ott`(Word / OpenDocument テキスト)を konoma 自身で Markdown に変換(純 Rust・外部ツール不要)し、Markdown レンダラで表示。`O`(アウトライン)/ `Tab` / `/` 検索 / `$…$` の数式描画がそのまま効く。見出し・太字/斜体/取り消し線・箇条書きと番号(文書の見たまま: `(a)`・`ア`・`①`・`第1条` など)・表(結合セルは左上に値)・画像・脚注/文末脚注・リンク(外部 URL と文書内の見出しへ)・テキストボックス・目次などのフィールドの保存済みの文字を表示する。変更履歴は最終版、コメントとヘッダー/フッターは出さない。数式(Word の OMML・ODF の MathML)は LaTeX に変換して数式描画し、変換できない式は文字のまま。`R` で変換後の Markdown を表示(`v`/`V` で選択・`y` でコピー)。文書ファイルそのものは書き換えないのでチェックボックスのトグルは無効。`.doc` はプレビューしない(`e` で Office アプリ)。パスワード付き・壊れた・大きすぎるファイル(上限は表計算と共通のパッケージ上限)は理由を表示。変換が上限(Markdown 1,000,000 バイト / 5,000 行・画像 300 枚・1 枚 16 MiB / 合計 96 MiB・表 20,000 セル)で打ち切られたら先頭を表示してタイトルに示す。既知の制限: 表のセルの中で 2 つ以上出てくる `*` `` ` `` `~~` は見た目の似た字に置き換わる(konoma の表の書式がエスケープを解さないため)。LibreOffice 製のファイルで確認済み・Microsoft Word 製は未確認。 **プレゼンテーション**(`.pptx`/`.pptm`/`.ppsx`/`.ppsm`/`.potx`/`.potm`/`.odp`/`.otp`)は文章に変換せず、konoma 自身が**スライドを絵として描いて**表示する(自前の DrawingML / ODF → SVG 描画を、監視つきの SVG プロセスで描画)。図形・文字・画像(EMF / WMF を含む)・グラデーションと効果・グループ・コネクタ・表・グラフ(3D は奥行きつき・遠近法なし)・SmartArt(保存された描画パーツから)を描く。スライドごとに `## スライド 3: タイトル` の見出し(非表示は `(非表示)` つき)の下に置き、発表者ノートは `ノート` と題した引用で出し、コメントは出さない。`J`/`K`(`page_next` / `page_prev`)で次/前のスライドへ移動(1 枚だけのときは何もしない)、状態行に `スライド 3/12` と出る。`R` で絵と**文字表示**(スライドを Markdown にしたもの: タイトルを先頭に、文字・箇条書き・表(結合セル)・画像・数式・`[chart: タイトル]` の印を、スライド上の位置の読み順に並べる・2 段組みは列ごと・日付/フッター/スライド番号のプレースホルダは出さない)を切り替える(今のスライドは保つ)。kitty / iTerm2 / sixel の無い端末(ハーフブロック)では文字表示が既定。Office のフォントは macOS / Linux にある書体に代替されるので、PowerPoint と改行位置が変わることがある。上限: 1,000 スライド・1 スライド 5,000 図形(上記の上限も適用)。描かないもの: 図形の 3D 効果・描画パーツの無い SmartArt(文字は文字表示に出る)・LibreOffice 独自の `svm` 画像・EMF+ だけの画像。古いバイナリの `.ppt` はプレビューしない(`e` で開く)。プレゼンは LibreOffice が描いた絵と見比べて確認しており、PowerPoint 自体とは比べていない。 |
| `code` | シンタックスハイライト(文法は 拡張子 → ファイル名 → 先頭行 で解決)。 |
| `text` | 素のテキスト。テキストらしいファイルの自動フォールバック先でもあります。 |

外部コマンド委譲:

```toml
[[preview.rules]]
glob = "*.{mp4,mov}"
command = "mpv {path}"      # {path} = 対象ファイル, {out} = 一時出力パス
detached = true             # TUI をブロックしない(別プロセスで開く)

[[preview.rules]]
glob = "*.{dot,gv}"         # Graphviz は内蔵が無いので委譲する。
render_as = "image"         # (mermaid はルール不要＝konoma が内蔵で描く。) render_as=出力を画像として表示
command = "dot -Tpng -o {out}.png {path}"   # シェルを経由しないので < > によるリダイレクトは書けない
```

`render_as` を省略する(または `"image"` 以外を指定する)と、コマンドの出力をキャプチャして
通常の windowed リーダーでテキスト表示します。コマンドが不在/失敗(非ゼロ終了・`{out}` 未生成)
した場合はクラッシュせず、安全に `[can not preview: <ext>]` へ降格し理由が添えられます。

**mermaid にはルールは要りません。** konoma は `.mmd`/`.mermaid` ファイルも
```` ```mermaid ```` フェンスも自前で描きます(純 Rust・Node もブラウザも不要)。挙動は上の
`[ui] mermaid` 系で調整できます。そのうえで「*mermaid.js そのもの*の出力が欲しい」
(mermaid.live や GitHub と同じエンジンで描かせたい)場合は、単体ファイルを公式 CLI の
[`mmdc`](https://github.com/mermaid-js/mermaid-cli) へ委譲できます:

```toml
[[preview.rules]]
glob = "*.{mmd,mermaid}"    # 標準の mermaid プラグインより先に評価される
render_as = "image"
command = "mmdc -q -i {path} -o {out}.png -t dark -b transparent -s 3"
```

`-i`/`-o` は入力/出力ファイル(出力の拡張子から svg/png/pdf を判別)、`-t` はテーマ
(`default` / `forest` / `dark` / `neutral`)、`-b` は背景色、`-s` は Puppeteer のスケール係数
(`3` = 3倍で描画。ズームしても解像度に余裕が残る)、`-q` は mmdc の進捗ログを抑制します
(これが無いとエラー行に混ざります)。`{out}` は意図的に拡張子を持たないので、
`{out}.png` と自分で付けた `.png` が mmdc への形式指定になります — konoma はその接尾辞つき
成果物を受け取ります。

**konoma が頼る他のツールと違い、`mmdc` は重い依存です。** 導入は
`npm install -g @mermaid-js/mermaid-cli`、Node 18.19+ / 20+ が必要で、Puppeteer 経由で実際の
ブラウザを動かします。つまりインストール時に Chromium が同梱で降ってきて、プレビューのたびに
それが起動します — 図の表示は即座ではなく 1〜2 秒かかると考えてください(委譲したコマンドは
30 秒で打ち切られます)。konoma 内蔵の mermaid 経路にはこれらは一切要りません。承知のうえで
選んでください。

このルールの限界が 2 つあります:

- 対象は**単体ファイルだけ**です。Markdown 内の ```` ```mermaid ```` フェンスは `markdown`
  レンダラが合成するので、常に konoma 内蔵の経路を通ります(`[[preview.rules]]` はファイル
  単位のマッチなので、ファイルの中までは届きません)。
- `*.md` に向けないこと。`mmdc` は Markdown を入力すると、図を1枚出すのではなく文書全体を
  書き換えます(各フェンスを生成した画像ファイルへ差し替える)。プレビューの用途には合いません。

`mmdc` が入っていない場合は、他の不在コマンドと同じように安全に降格します。
`[external] preview_commands = false` にすれば(他の委譲もろとも)無効化でき、ルール一覧を
書き換える必要はありません。

どのルールにも合わずテキストにも見えないファイルは、安全な
`[can not preview: <ext>]` 画面になります — konoma は未知の入力でクラッシュせず、
任意ツールの不在はヒント表示に降格します。

## `[plugins.<id>]` — プラグインの切替と設定

プレビューは標準プラグインと、子プロセスを含むユーザー追加のプラグインが作ります。標準は `markdown`・`mermaid`・`math`（Markdown 中の数式）・`svg`・`image`・`csv`（CSV と TSV）・`spreadsheet`・`document`（Word）・`presentation`・`archive`・`code`・`video`・`pdf`。`konoma --plugins` は、どのプラグインがどのファイルを表示するかを、ファイルが決まる順に一覧します：自分の `[[preview.rules]]` が先、次にユーザープラグイン、次に標準プラグイン、次にプレーンテキスト、最後に `[can not preview]`。

```toml
[plugins.video]
enabled = false      # 担当のファイルは次の段へ: テキストとして読めればテキスト、そうでなければ [can not preview]

[plugins.csv]
rainbow = false      # CSV / TSV の列をモノクロに
```

- `enabled`（既定 `true`）— `false` でそのプラグインを止めます。未知の `id`・`true`/`false` でない値・止められないプラグインは起動時に知らせます。
- `command`（文字列、既定は未指定）— この表の `id` で子プロセスプラグインを登録します。空文字・空白だけは不可。`/` のない名前は `PATH` の絶対ディレクトリから探索し、絶対パスは直接、`/` を含む相対パスは konoma の起動ディレクトリから解決します。実行可能な通常ファイルが必要で、シェルは使いません。`enabled = false` なら読み込みません。manifest の `id` は表の `id` と一致する必要があります。
- `args`（文字列配列、`command` 指定時の既定 `[]`）— 自動追加する `--serve` の前にそのまま渡す引数です。例は `command = "python3"` と `args = ["/absolute/path/plugin.py"]`。子は専用作業ディレクトリで動くため、スクリプト・ファイルは絶対パスにしてください。konoma は文字列を変更せず渡し、相対パスを検証しません。`command`・`args` の型違いや空の `command` は報告し、プログラムを読み込みません。`command` がなければ `args` はこのホスト設定でなく、プラグインが宣言している場合はその独自設定です。manifest は接続開始の通信で取得し、`--manifest`・`--version` のモードは要求しません。
- `read_dirs`（ディレクトリ文字列の配列、既定 `[]`）— ユーザー追加プラグインのためにホストが読める範囲を広げます。既定はタブのルートとプレビュー中ファイルの親（開いた場所とシンボリックリンク解決後の両方）です。存在するディレクトリを絶対パスまたは `~`・`~/...` で指定します（`HOME` で展開）。型違い・相対パス・不在またはディレクトリでないパスは報告して無視し、同じ配列の正しい項目は使います。標準プラグインはこの設定があっても無制限です。これはホストによる読み取りの範囲で、プラグイン自身のファイル操作をサンドボックス化しません。
- 以上のホスト設定と下記の `read_only` を除くキーは、プラグイン自身の設定です。対応する `[ui]` のキーを置き換えます：古い `[ui]` の名前も読まれ、プラグインの表に値が無いときに使われます。両方あればプラグインの表が勝ちます。そのプラグインに無いキー（`[plugins.markdown] foo = 1` など）は起動時に知らせ、無視します。プラグインが宣言した型と違う値（`true` / `false` のはずの `[plugins.csv] rainbow = "yes"` など）は起動時に名指しで知らせ、そのプラグインの既定が使われます。
- `read_only`（既定 `false`）— `true` にすると、そのプラグインの書き込む操作を止めます。止めるのは、プラグイン自身が「書き込む」と宣言した操作です（プラグインは自分の操作を宣言します。下の `[keys.<プラグイン id>]` を参照）。そのキーは理由を表示して何もせず、ヒントも出しません。標準プラグインはまだ操作を宣言していないので、標準には今は効きません。
- プラグイン自身の操作のキーは `[keys.<プラグイン id>]` で付け替えられます（`W = "width"` で操作 `width` のキーを `W` に、`w = "noop"` でキーを外す）。フッターと `?` ヘルプも追随します。ホストが使うキーは断られ（操作は `Space` のメニューに残る）、起動時のメッセージで知らせます。
- プラグインのプロジェクト画面へ移るキーも操作で、名前は `goto_<画面 id>` です。`[keys.git]` の `B = "goto_branches"` でブランチ画面へ移るキーを `b` から `B` に付け替え、`b = "noop"` で外します(Tab では引き続きその画面へ行けます)。フッター・`?` ヘルプ・タブバーも追随します。ホストが使うキーや他のジャンプのキーは断られ、そのジャンプは既定のキーのままです。押し込まれていない画面にはすべて `goto_<画面 id>` があり、既定のキーが無い画面にもあります(git・jj プラグインの `goto_log`・`goto_graph`): `L = "goto_log"` でログ画面にキー `L` を付けられます。
- 古い画面別テーブル(`[keys."git.changes"]`・`[keys."jj.log"]`・`[keys.git_changes]` など)は古い名前として読みます。対応する操作があるエントリ(`git_stage` -> `stage`、`git_open_branches` -> `goto_branches` など)は `[keys.git]` / `[keys.jj]` へ移し、起動時に 1 回案内します(`[keys.git] x = "stage" に書き換えてください`)。対応する操作が無い古い操作(jj の `git_stage` など)は何もせず、「no effect」と案内します。`[keys.git]` / `[keys.jj]` は同じキー・同じ操作の古いエントリより優先され、`"git.<画面>"` は `git_<画面>` より優先されます。`noop` は、そのキーがその画面の操作(またはジャンプ)で、他の画面が使っていない時だけ移ります。複数画面で共有するキー(`s`・`d`・`c`)は従来どおり「その画面だけ」の意味で残ります。単体アプリは `[keys.<プラグイン id>]` だけを読みます。これらの表に書いたホストの操作(`git_close`・`git_launch_tool`・`refresh` など)はプラグインの操作ではないので、書いた場所に残り、その画面だけで効きます。古いハブの操作名のうち一部は、別のテーブル(`[keys.tree] "g" = "git_open_log"` など)に書いても働きます(これらには書き換えの案内は出ません): `git_open_log`・`git_open_graph`・`git_open_branches`・`git_open_worktrees`・`git_worktree_diff`・`git_commit`・`git_stage_all`・`git_unstage_all`・`jj_sync`・`git_graph_toggle_all`・`branch_create`・`worktree_create` は、`p` と同じくプロジェクトを開き、リポジトリのプラグインにその操作があればそれを実行します(プロジェクトの画面に書いた場合は、開いているプロジェクトの操作を実行します)。`worktree_close` は `p` と同じくプロジェクトを開きます。古い画面の行や一覧に対して働いていたそれ以外の名前(`git_stage`・`git_open_detail`・`branch_checkout`・`git_screen_next` など)は、プロジェクトの画面の外では何もしません。単体のプログラム `konoma-vcs [ディレクトリ]`(省略時はカレントディレクトリ)は、そのディレクトリの git または jj のプロジェクトを同じ画面で開きます。ディレクトリが無い・ディレクトリでない・プロジェクトが無い(または引数が正しくない)ときは終了コード 2、ディレクトリを読めない・プロジェクトを開けない・端末が使えない(端末で実行していない場合を含む)ときは 1 で終わります。
- **古い名前は起動時に1回だけ案内します**。下の表の `[ui]` の名前を設定がまだ使っていて、プラグイン側のキーが未設定のとき、フッターに `設定: [ui] md_alerts は古い名前です — [plugins.markdown] alerts に書き換えてください`（残りは `(ほか n 件)`）と出ます。古い名前はそのまま動き、値を移すと案内は消えます。問題（読めない設定・キーの衝突・`[plugins.*]` の誤り）は先に並べ、この案内は最後です。端末の幅に全部入らないときは、メッセージを途中で切らずに `(ほか n 件)` で終わります。

| プラグイン | 設定 | 既定 | 置き換える `[ui]` のキー |
|---|---|---|---|
| `csv` | `rainbow` | `true` | `[ui] csv_rainbow` |
| `spreadsheet` | `rainbow` | `csv` に従う | `[plugins.csv] rainbow`・`[ui] csv_rainbow` |
| `markdown` | `task_states` | `[" ", "x"]` | `[ui] md_task_states` |
| `markdown` | `autolink` | `true` | `[ui] md_autolink` |
| `markdown` | `alerts` | `true` | `[ui] md_alerts` |
| `markdown` | `emoji` | `true` | `[ui] md_emoji` |
| `markdown` | `frontmatter` | `true` | `[ui] md_frontmatter` |
| `markdown` | `footnotes` | `true` | `[ui] md_footnotes` |
| `markdown` | `inline_html` | `true` | `[ui] md_inline_html` |
| `markdown` | `details` | `"auto"` | `[ui] md_details` |
| `markdown` | `table_align` | `"left"` | `[ui] md_table_align` |
| `markdown` | `image_align` | `"center"` | `[ui] md_image_align` |
| `code` | `syntax_highlight` | `true` | `[ui] syntax_highlight` |
| `svg` | `max_px` | `800` | `[ui] svg_max_px` |
| `mermaid` | `mode` | `"image"` | `[ui] mermaid` |
| `mermaid` | `theme` | `"dark"` | `[ui] mermaid_theme` |
| `mermaid` | `curve` | `"basis"` | `[ui] mermaid_curve` |
| `mermaid` | `routing` | `"splines"` | `[ui] mermaid_routing` |
| `mermaid` | `rows` | `24` | `[ui] mermaid_rows` |
| `math` | `mode` | `"image"` | `[ui] math` |
| `math` | `color` | `"#d0d0d0"` | `[ui] math_color` |
| `git`・`jj` | `path_style` | `[ui] path_style` に従う | なし(書き換えではなく、案内も出ません)。プロジェクトの画面のパス表示(`"relative"`・`"home"`・`"full"`)だけを、プラグイン側で上書きする設定です。`[ui] path_style` はそのまま残り、既定の値になります |
| `git`・`jj` | `commit_meta_align` | `"right"` | `[ui] commit_meta_align` |
| `git`・`jj` | `graph_max_branches` | `12` | `[ui] graph_max_branches` |
| `git`・`jj` | `graph_base_branches` | `[]` | `[ui] graph_base_branches` |
| `git` | `worktree_dir` | `"../"` | `[git] worktree_dir` |
| `jj` | `confirm_sync` | `true` | `[ui] confirm_jj_sync` |

値の意味は上の `[ui]` の各キーにあります。ほかのプラグイン（`image`・`video`・`pdf`・`archive`・`document`・`presentation`）は、今のところこの表から設定を受け取りません。Word 文書は、変換済み文書では表示しない front matter を除き、`markdown` プラグインと同じオプションで描画します。スライドのテキスト表示も同様です。特定のプラグインでなく表示そのものに属する設定（`wrap`・`line_numbers`・`git_gutter`・`tab_width`・`image_render_scale`）は `[ui]` のまま、外部プロセスのスイッチは `[external]` のままです。

## `[editor]` — 外部エディタ

konoma はファイル内容を自分では編集しません。`e` はあなたのエディタに委譲します。

```toml
[editor]
command = "nvim"            # 全体の既定
[editor.ext]
md = "code -w"              # 拡張子ごとの上書き(ドット無し)
rs = "nvim +{line} {path}"  # {line} = プレビューで見ていた行
```

解決順: `[editor.ext]` → `editor.command` → `$VISUAL` → `$EDITOR` → `vim`。
値はコマンド+引数(空白区切り)。`{path}` があれば置換、無ければ末尾に追加されます。

**プレビューの表示行で開く。** windowed プレビュー(素のテキスト・コード・`R` の生 Markdown)から
`e` を押すと、キャレット行でエディタが開きます。`{line}` トークンで行の渡し方を明示できます
(`code -g {path}:{line}`・`hx {path}:{line}`・`nvim +{line} {path}`)。`{line}` が無くても
主要エディタは自動対応します — vim 系(`+N`+その行を画面先頭へスクロールする `zt`)・
VS Code(`-g path:N`)・Sublime/Helix/Zed(`path:N`)。それ以外のエディタは先頭で開きます。
装飾 Markdown はソースを折返し直すため、画面先頭に見えているテキストをソースから探して
該当行に着地します(`R` の生ソースなら正確なキャレット行)。リンク/チェックボックス/
コードブロックを `Tab` でフォーカスして画面内にあるときは、そのアイテムの行で開きます。
Mermaid と画像は常に先頭です。

## `[git]` — git 連携

| キー | 既定 | 説明 |
|---|---|---|
| `tool` | `"lazygit"` | ツリー・プレビュー・diff・プロジェクトの変更画面の `!` で起動する外部 git ツール(コマンド+引数)。 |
| `diff` | `"unified"` | diff の初期レイアウト: `"unified"`(縦) / `"split"`(左右) / `"auto"`(幅で判断)。実行時は diff 内 `s` で巡回。 |
| `media_diff` | `"auto"` | 画像/PDF/SVG の並べて表示「diff」の初期レイアウト(`[ui] diff_view = "rendered"` がこれらの種別の時 — 下のガイド参照)。`"auto"`(既定)は絵が大きく映る方(左右/上下)を選ぶ。`"side"`(別名 split/horizontal/side-by-side)は常に左右、`"stack"`(別名 vertical/stacked/unified)は常に上下。上の `diff` とは別の設定(意味が違うため — 共有すると "auto" が 2 つの無関係なレイアウトで別の既定を意味してしまう)。実行時は並べて表示中に `s` で巡回(auto → side → stack → auto)。 |
| `worktree_dir` | `"../"` | ワークツリー画面の `c` が新しいワークツリーを作る場所。**メイン**ワークツリー基準で解決されるので、どのワークツリーから作っても位置がぶれません。ディレクトリ名はブランチ名（`/` は `-` に置換）。リポジトリ内を指すこともできますが、その場合は `.gitignore` か `.git/info/exclude` への登録が**自分で**必要です（konoma は書き足しません）。 |


## `[jj]` — jj (Jujutsu) 連携

**プレビュー版。** ツリー・diff・プロジェクトの画面(`p`)は一通り揃っているが、`jj workspace` の一覧は未対応で、jj 自体が 1.0 前・月次で破壊的変更がある。konoma はバージョンを決め打ちせず、起動時に一度`jj` を試して、答えられなければ git に落ちる。

git に対応するものが無い設定だけを置く。jj リポジトリの扱いはそれ以外すべて `[project] vcs` と
jj 自身が決める。**konoma は jj リポジトリを読むだけ**で、全呼び出しに `--ignore-working-copy` が付くため
作業コピーをスナップショットせず、書き込み系のキーは提示しない。

| キー | 既定 | 説明 |
|---|---|---|
| `tool` | `"lazyjj"` | プロジェクトの変更画面で `!` を押したときに起動する外部 jj ツール(`[git] tool` の jj 版)。未導入なら起動できなかった旨を flash する。 |

## `[project]` — プロジェクトの版管理

| キー | 既定 | 説明 |
|---|---|---|
| `vcs` | `"auto"` | `"auto"` は git が答えられる場所では Git、それ以外では `.jj` と `jj` バイナリがあれば Jj を使います。`"git"` は常に Git。`"jj"` は colocated でも Jj を優先し、Jj が利用できなければ Git に戻ります。未知の値は `auto` です。 |

旧名 `[external] vcs` も読み込み、起動時に改名を知らせます。両方あれば `[project] vcs` が優先します。`[external] git = false` のとき、colocated repo は `vcs = "auto"` または `"jj"` なら Jj、`"git"` なら Git が無効のままです。ツリーの題は有効な Git のブランチ記号、または Jj の `@` を表示します。Agent Watch は両方で開始時点からの差分を表示します。Jj の読み取りは常に `--ignore-working-copy` を使い、内部保存形式には触れません。明示的な sync だけがスナップショットを書き込みます(`[plugins.jj] confirm_sync = false` でない限り、確認の後)。

## `[project]` — プロジェクトの版管理

| キー | 既定 | 説明 |
|---|---|---|
| `vcs` | `"auto"` | `"auto"` は git が答えられる場所では Git、それ以外では `.jj` と `jj` バイナリがあれば Jj を使います。`"git"` は常に Git。`"jj"` は colocated でも Jj を優先し、Jj が利用できなければ Git に戻ります。未知の値は `auto` です。 |

旧名 `[external] vcs` も読み込み、起動時に改名を知らせます。両方あれば `[project] vcs` が優先します。
`[external] git = false` のとき、colocated repo は `vcs = "auto"` または `"jj"` なら Jj、
`"git"` なら Git が無効のままです。ツリーの題は有効な Git のブランチ記号、または Jj の `@` を表示します。
Agent Watch は両方で開始時点からの差分を表示します。Jj の読み取りは常に `--ignore-working-copy` を使い、
内部保存形式には触れません。明示的な sync だけが確認後にスナップショットを書き込みます。

## `[external]` — 外部プロセスの on/off スイッチ

konoma が起動する外部プロセスを1個ずつ on/off できます。全キーの既定は `true`。
`[external]` セクション自体が無い、あるいは中の項目が無い場合も既定は `true` のまま
なので、何も書かなければ挙動は変わりません。

| キー | 既定 | 説明 |
|---|---|---|
| `git` | `true` | git 連携: status の色・ガター・Git ビュー・stage/unstage/commit/checkout/branch(`src/git.rs`・git CLI + 組込み git2/libgit2 経由)。`false` は Git を無効にします(Jj は `[project] vcs` に従います)(読み取りは全て空/`None`、書き込みは全てエラー)。`p`(Git ビューを開く)は「repo でない」とは別の文言で無効を知らせます。なお**この設定に関わらず、`git` 実行ファイルが見つからない環境では git 連携は自動でオフになります**(初回使用時に一度だけ判定)。その場合 `p` は「ディレクトリが repo でない」ではなく「git が見つかりません」と知らせます。 |
| `git_tool` | `true` | `!` で起動する外部 git ツール(上の `[git] tool`・既定 lazygit)。 |
| `pdf` | `true` | **外部フォールバック**のラスタライザ(macOS 同梱の `qlmanage`/`sips`)。主レンダラ(`hayro`・純 Rust・このフラグに関係なくプロセス内で解析/描画)がその PDF の1ページ目を描画できなかった時(暗号化・破損など)だけ試されます。`false` にするとこれらの外部ツールは一切起動しませんが、PDF プレビュー自体(ページ描画・ページ数取得)は `hayro` により動作し続けます。**macOS 以外ではこのフラグは実質無効**です(起動する外部 PDF ツールがそもそも無いため)。 |
| `video` | `true` | **外部フォールバック**の抽出ツール(`ffmpegthumbnailer`/`ffmpeg`)。内蔵デコーダ(純 Rust・このフラグに関係なくプロセス内で常に動く)が扱えないファイル=`.mp4`/`.m4v`/`.mov` と `.mkv`/`.webm` の H.264/HEVC 以外の時だけ使う。`false` でもそれらを起動しないだけで、これらのコンテナの H.264/HEVC のサムネイルは出る(上の `pdf` と `hayro` の関係と同じ)。 |
| `remote_images` | `true` | Markdown 内の `http(s)://` 画像取得。`curl` 等の外部プロセスではなく `ureq`(rustls)でプロセス内実行します。 |
| `update_check` | `true` | crates.io から入れたプラグインの更新を、公開 sparse index で 24 時間に 1 回まで、裏のスレッドで確認します。User-Agent は `konoma/<版>` だけで、利用者の情報は送りません。起動時に最後に確認した日時だけを konoma のデータ置き場に保存します。`konoma plugin list` は標準・追加プラグインを表示し、期限を設けて索引を再確認します。1日の回数制限は適用せず、保存した日時も更新しません。確認できなかった場合はその旨を示し、更新できる版と konoma 本体の更新が必要な版を分けて表示します。`[external] update_check = false` で起動時と一覧表示時の確認を止められ、一覧には確認が無効であることを表示します。 |
| `office_apps` | `true` | Office 文書(Word/Excel/PowerPoint/ODF)で `e` や `o` を押すと、`$EDITOR`(`e`)や OS の既定(`o`)に zip を渡さず GUI アプリで開く。Microsoft Office(macOS)→ LibreOffice → OS の既定の順。`false` なら何も起動しない。`[editor.ext]` で拡張子を指定していればそちらが優先。 |
| `open_links` | `true` | URL/ファイルを OS のハンドラで開く(macOS は `open`、それ以外は `xdg-open`)。Markdown リンク・パス貼付ジャンプ(`P`)・`o`(ファイルを他のアプリで開く)等。 |
| `preview_commands` | `true` | `[[preview.rules]] command = "..."` への委譲。`false` にすると、そのルールは「マッチしなかった」扱いになり `[can not preview]` へ落ちます(`markdown`/`image`/`pdf` 等の builtin レンダラには影響しません)。 |

無効化された機構は、任意ツールが不在のときと**同じ形で安全に降格**します: PDF/動画は
既存の「表示できません」ヒントへ、無効化したリモート画像は画像の代わりにテキストの
プレースホルダへ、無効化した `command` ルールは `[can not preview]` へ — クラッシュは
しません。

PDF や動画など 1 種類のプレビューだけ止めたいときは、`[[preview.rules]]` でなく
`[plugins.<id>] enabled = false` を使います(`[external]` は外部プロセスを、`[plugins.<id>]` は
標準プラグインを止めます)。

`[ui] lang` は既に「明示 / `"auto"`」の切替を持っています(OS 言語取得は
`sys-locale` クレート経由 — 外部プロセスは起動しません)。`lang` を明示
(`"en"`/`"jp"`)すればこの取得自体が呼ばれないため、`[external]` に専用フラグは
足していません。

## `[keys]` — キーバインド

すべてのコマンドが再割当できます。モデルは「**文脈(今見ているもの)ごとに キー → アクション
を割り当てる**」helix 流:

```toml
[keys.tree]
"J" = "navigate:half_down"     # 大文字 = Shift 込み
"ctrl-g" = "open_git_view"     # ctrl-x / c-x
"space d" = "file_delete"      # 2 トークン = 和音(メニューのキー + そのメニューの中のキー)
"o" = "noop"                   # 既定の割当を消す

[keys.global]                  # すべての文脈が継承
"Q" = "quit"
```

既定のキーは 1 つの設計(層)に沿っていて、同じキーはどこでも同じ意味です: アプリ全体のキー(`?` `Q` `F` `P` `t` `T`
`[` `]` `1`-`9`)・基本のキー(`j` `k` `g` `G` `/` `n` `N` `r` `y` `Y` `v` `V` `m` `'` `Ctrl-t` `,` `Space` `Esc` `Enter` `q`)・
表示の種類ごとのキー(画像のズーム・ページ送りの `J` `K`・アウトラインの `O`・表現の巡回の `R`)・動詞の `e`(編集)・
`o`(他のアプリで開く)・`p`(プロジェクトの画面)・`!`(プロジェクトのツール)。どれも下の方法で変えられ、`?` ヘルプとフッターは
常に今の割当どおりのキーを表示します。既定の全表は[キーマップ一覧](../keymap/)にあります。

### 文脈

キーは、その文脈自身の表 → 同じ種類の表示で共通のキー → 基本のキー(`j`/`k`/`Space`)→ `global` の順に探されます。文脈名:

| 文脈 | 見ているもの |
|---|---|
| `global` | すべての文脈が継承(タブ・ヘルプ・終了・フォロー・パス貼り付けジャンプ) |
| `tree`・`tree_visual` | ツリー、およびその範囲選択(`v`) |
| `text` | ソースコードとプレーンテキスト(表示できないプレビューも) |
| `document` | 装飾した文書: 描画した Markdown・Word・スライド・mermaid 図 |
| `text_visual` | テキスト/文書プレビューの文字・行選択(`v` / `V`) |
| `image` | 画像・SVG・PDF のページ・動画サムネイル |
| `table` | CSV / TSV / アーカイブ / 表計算の表。`table_cell` はセル全文ポップアップ(`Enter`) |
| `canvas` | プラグインが自分で描く表示(セルと画像)。ホストが持つのは全体のキー(層 0)・`q`・`Esc`・`Space` と `,`(メニュー)・`e` `o` `p` `!`・`R` `J` `K` `O`・どのファイルのプレビューでも同じ意味のキー(`y` `Y` コピー・`m` `'` ブックマーク・`r` 読み直し・`Ctrl-n` `Ctrl-p` 次/前のファイル。`Ctrl-t` は予約するだけで canvas では何も起きない)。スクロール・検索・選択・矢印・`Home` / `End`・`PageUp` / `PageDown`・`Enter`・`Tab` はプラグインのもので、プラグインが宣言した操作を通してだけ届く(文字入力を求めている間は文字として届き、ホストが持つのは `Esc` だけ) |
| `sort` | 旧・並べ替えメニュー(下記)。ほかに `bookmarks`・`tabs`(タブ一覧)・`outline`・`info`・`help` |
| `diff` | 1 ファイルの git / jj の diff(git ビルド) |
| `git.changes`・`git.log`・`git.graph`・`git.graph_picker`・`git.branches`・`git.worktrees`・`git.detail` | git リポジトリのバージョン管理の画面(git ビルド)。`git.worktrees` はリンクワークツリー一覧、`git.graph_picker` はグラフのブランチパネル、`git.detail` はコミットの詳細。ここに書いたホストの操作(`git_close`・`refresh`・`git_launch_tool`・`noop` など)はその画面だけで効き、プラグインの操作は `[keys.git]` / `[keys.jj]` へ移って書き換えの通知が出ます(上の `[plugins.<id>]` を参照) |
| `jj.changes`・`jj.log`・`jj.graph`・`jj.graph_picker`・`jj.branches`・`jj.worktrees`・`jj.detail` | 同じ画面を jj リポジトリで開いたとき。最初は `git.*` と同じキーで、違うのは少数(`jj.changes` の `s` は取り込み) |
| `git`・`jj` | バージョン管理のプロジェクトの画面(`p`)のプラグインのキー表。そのキーはプラグインの操作で、`[keys.git]` / `[keys.jj]` で付け替えます(上の `[plugins.<id>]` を参照) |

ドットを含む名前は TOML では引用符が要ります: `[keys."git.changes"]`。

文脈ができる前の名前も読みます: `preview_text`(= `text` + `document`)・`preview_text_visual`
(= `text_visual`)・`preview_image`(= `image`)・`preview_table`(= `table`)・`preview_git_diff`
(= `diff`)・`git_changes`・`git_log`・`git_graph`・`git_graph_picker`・`git_branches`・`git_worktrees`・`git_detail`(= 同名の `git.…` と `jj.…`)。起動時に、それぞれ何へ書き換えればよいかを知らせます。同じ文脈を新旧両方の名前で書いたときは新しい名前が勝ちます。旧名の表はそれが指すすべての文脈に効くので、`[keys.preview_text]` に書いたキーは `text` と `document` の両方に届きます。

### キー表記

単文字(大文字=Shift 込み)・`space`・リテラル `0 $ ! + - = . / ' ,`・修飾 `ctrl-<k>`(別名 `c-<k>`)・名前付き `tab enter esc backspace delete up down
left right home end pageup pagedown`。`Esc`/`Enter`/`Tab`/`Shift-Tab`/矢印/`Home`/`End` とテキスト入力中のキーは固定で再割当できません。ただし、それぞれが実行する操作には名前があり(`cancel`・`tab_list_activate`・`outline_jump`・`picker_apply`・`toggle_focused_item`・`link_open` ほか)、別のキーを足して割り当てることはできます。

### メニューと和音

2 つ目のキーで項目を選ぶメニューを開くキーが 3 つあります: `y`(コピー)・`,`(並べ替えと表示)・`Space`(操作)。
2 トークンの和音はそのメニューを編集します: `"y x" = "copy_name"`・`", x" = "sort_size"`・`"space x" = "file_delete"`。

- **`[keys.<文脈>]` の和音は、その文脈のメニューだけを変えます。** ツリーの `y`(パス)・表の `y`(セル/行/列)・
  ブランチ一覧の `y`(ブランチ名)は別のメニューで、ツリーの `,`(並べ替え・パスの表示様式・隠しファイル)と
  テキストプレビューの `,`(パスの表示様式・折り返し)も別です。最初のキーがその文脈でメニューを開かない和音は、
  起動時に知らされて無視されます。
- **`Space` はツリーとその範囲選択ではファイルメニュー**で、そこでは `"space x"` で編集できます。それ以外の文脈では、
  `Space` は**その画面で今動く操作から作られるメニュー**を開き(各操作は既に持つキーか、専用の 1 文字で並ぶ)、
  メニューとしては編集できません — 操作のほうをキーに割り当ててください。キーを別の所へ動かした操作や、
  単キーを持たない操作が 1 打鍵で届くのはこのためです。
- **`[keys.global]` の和音は従来どおりすべての文脈に届きます**(`"y x"` はすべての `y` メニューに足されます)。
- 旧 `[keys.sort]` の表は、ツリーの `,` メニューとして読まれます(並べ替えの項目がそちらへ移ります)。

### アクション名

アクション名は snake_case の文字列です — 注釈付きの全一覧は
[`config.example.toml`](https://github.com/LESIM-Co-Ltd/konoma/blob/main/config.example.toml)
にあります。主なグループ(括弧は既定のキー。キーの無い操作はメニューから、またはキーを割り当てて使います):

- **移動**: `navigate:down|up|top|bottom|page_down|page_up|half_down|half_up|left|right|line_home|line_end`
- **ツリー**: `quit`(`Q`)・`close_tab_or_quit`(`q`)・`tree_descend`(`l`)・`tree_leave`(`h`)・`tree_activate`(`Enter`)・`filter_start`(`/`)・`toggle_hidden`(`.`)・`refresh`(`r`・全文脈で効く)・`toggle_info`(`i`)・`request_edit`(`e`・プレビュー・diff・変更一覧の行でも効く)・`open_external`(`o`・下記)・`set_anchor` / `reset_anchor`(`a` / `A`)・`enter_visual`(`v`)・`toggle_select`(`V`)・`open_in_new_tab`(`Ctrl-t`=カーソル下のエントリを別タブ(前面)で開く)
- **並べ替えと表示のオプション**(`,` メニュー): `open_sort_menu`・`sort_name`・`sort_size`・`sort_modified`・`sort_ext`・`sort_toggle_reverse`・`sort_toggle_dirs_first`・`cycle_path_style`・`toggle_wrap` — ツリーの `s` と `p` は既定では割り当てられていません(`,` メニューにあります)。戻したいときは `open_sort_menu`(今いる画面の `,` メニューを開く)/ `cycle_path_style` を好きなキーに割り当ててください
- **ブックマーク**: `mark_set`(`m`)・`mark_jump`(`'` = 一覧を開く。一覧内の素の英字はジャンプ)・`bookmark_edit`(`ctrl-e`)・`bookmark_delete`(単キー無し: ブックマーク一覧の `Space` メニューの `d`)・`bookmark_close`。`m`/`'` はツリーとプレビューの両面に既定割当(プレビューでは表示中ファイルを登録)。
- **コピー**(`y` メニュー): `copy_name`・`copy_relative`・`copy_full`・`copy_parent`・`copy_at_ref`(AI チャット用 `@相対パス`)・`copy_code_block`(`y c` = `Tab` でフォーカス中の Markdown コードブロックをコピー。フォーカス中のときだけメニューに出ます)
- **ファイル管理**(ツリーの `Space` メニュー): `file_create`・`file_rename`・`file_delete`・`file_copy`・`file_cut`・`file_paste`・`file_duplicate`(`Space→D`=カーソル/選択をその場に複製。例 `note copy.md`)
- **他のアプリで開く**(`o`)と**編集**(`e`): `open_external` はファイルをそれ用のアプリに渡します — Office ファイルは Microsoft Office / LibreOffice / OS の既定、それ以外は OS の既定(`open` / `xdg-open`)。ディレクトリは開きません。バックグラウンドで動きます。`[external] office_apps` と `[external] open_links` で止められます。`request_edit`(`e`)はエディタ(`[editor]`)を、見ている行で開きます。Office ファイルでは `o` と同じく Office アプリで開きます。
- **プレビュー**: `preview_back`(`q`)・`search_start`(`/`)・`search_next` / `search_prev`(`n` / `N`: 次/前の一致 — 検索していないときは次/前の変更箇所)・`preview_enter_visual`(`v`)・`preview_enter_visual_line`(`V`)・`preview_copy_selection`・`preview_copy_selection_ref`(`Y` = `@path#L12-34`)・`toggle_outline`(`O`: 見出しアウトライン。`Enter` で見出しへジャンプ = `outline_jump`。ページでできたプレビュー — PDF・ブック・プレゼン — で 2 ページ以上あるときは代わりにページの一覧: 「ページ n」・シート名・「Slide n: 題」で今のページに印、`Enter` でそのページへ。1 ページだけなら何もしない)・`cycle_representation`(`R`=表現の巡回。旧名 `toggle_markdown_raw` も読める: 装飾表示 ⇄ 生のソース。プレゼンではスライドの絵 ⇄ 文字の表示〔今のスライドを保つ〕。diff の `"preview"` 表現を見ているときは diff に戻る。プラグインが 2 つ以上の表現を宣言しているときは宣言順に巡回する — 表の表現は 1 つなので出ない)・`link_focus_next` / `link_focus_prev`(`Tab` / `Shift-Tab`)・`link_open`(`Enter`=同タブ。フォーカス中のチェックボックスや `<details>` なら切り替える)・`toggle_focused_item`(同じ切り替えを独立した操作にしたもの: キー無し、`Space` のメニューにある)・`open_link_new_tab`(`Ctrl-t`=ローカルリンクのみ別タブ。アンカーはその場で移動・URL は外部で開く)・`image_zoom_in` / `image_zoom_out` / `image_zoom_reset`(`+` `-` `=`)・`page_next` / `page_prev`(`J` / `K`・画像面と画像/PDF/SVG の diff 面の `PageDown` / `PageUp`(diff ではスクロールの代わりにページを送る): PDF のページ・表計算のシート・プレゼンのスライド・画像/PDF の diff では PDF のページを両側同時に送る。旧名 `pdf_next_page`・`pdf_prev_page`・`sheet_next`・`sheet_prev`・`media_diff_page_next`・`media_diff_page_prev` も別名として使える)・`preview_next_file` / `preview_prev_file`(`Ctrl-n` / `Ctrl-p`=ツリー表示順で次/前のファイルへ。ディレクトリはスキップ・端で wrap)
- **選択とオーバーレイ**: ツリーの範囲選択の `visual_select_siblings`(`a`)・`visual_select_all`(`A`)・`visual_commit`(`v`)、プレビューで選択中の `preview_exit_visual`(`v` / `V` / `q`)、diff の `preview` 表現の画像で `image_return_to_diff`(`R`)、ブックマーク一覧の `bookmark_jump`(`Enter`)、ファイル情報の `info_close`(`i` / `q`)、アウトラインの `toggle_outline`(`O`)と `outline_jump`(`Enter`)。
- **テーブル**(`table`): `table_copy_cell` / `table_copy_row` / `table_copy_column`(`y` メニュー)・`toggle_table_cell`(`Enter`= カーソル位置のセルの全文ポップアップ。グリッドは幅の広いセルを `…` で切り詰めるので、こちらは切り詰めない全文を折返しで表示し `j`/`k`/`g`/`G`/PageUp/PageDown でスクロールできます。`q`/Esc/`Enter` で閉じる。ポップアップ自身のキーは `[keys.table_cell]`)
- **Agent Watch**: `toggle_follow`(`F`)・`toggle_changed_filter`(`C`)・`jump_next_change` / `jump_prev_change`(ツリーの `n` / `N` = 次/前の変更ファイル、diff の `Ctrl-n` / `Ctrl-p` = 次/前の変更ファイル)・`diff_next_change` / `diff_prev_change`(diff の `n` / `N` = ファイル内の次/前の変更ブロック)・`toggle_follow_diff_scope`(フォロー diff 内で「開始以降」⇄ フル git diff を切替 — diff の `,` メニューのキー `f`)
- **パス貼り付けジャンプ**(`global`): `paste_jump`(`P`) — クリップボードのパス/GitHub リンクを読んでその場所へジャンプ(reveal+プレビュー)。ローカルの絶対/相対パス・GitHub `blob`/`raw` URL・`#L123` / `:123` の行アンカーに対応。対象が root 外ならそのリポジトリへ root を切替えます。
- **Git**(ホスト): `open_git_view`(`p`= ツリー・プレビュー・diff からプロジェクトの画面を開く)・`open_git_diff_cursor`(`d`・ツリー)・`git_launch_tool`(`!`・ツリー、プレビュー、diff、プロジェクトの変更画面から。ほかのプロジェクトの画面では何も起動しません)・`list_filter_start`(プロジェクトの一覧の `/`)・`cycle_diff_layout`(`s`: テキスト diff は unified/split/auto を巡回 — `[git] diff`。メディア diff は auto/side/stack を巡回 — `[git] media_diff`)・`cycle_diff_view`(`R`・全画面 diff で、そのファイルで使える表示を巡回 — `[ui] diff_view`。プロジェクトの画面の `R` は何も起きません)・`git_diff_discard`(diff の `x`)・`git_close`(プロジェクトの最上位の画面の `q` / `h`= `p` を押した場所へ戻る)
- **プロジェクトの画面**(`git` と `jj` プラグイン。`[keys.git]` / `[keys.jj]` で付け替えます。画面はタブで、`Tab` / `Shift-Tab` で巡回します。この 2 つのキーはホストのものです)。移動は `goto_changes`(`p`)・`goto_log` と `goto_graph`(既定のキー無し)・`goto_branches`(`b`)・`goto_worktrees`(`w`・git のみ)。git の操作: `stage`(`s`)・`stage_all`(`S`)・`unstage`(`u`)・`unstage_all`(`U`)・`discard`(`x`・確認あり)・`commit`(`c`)・`diff`(`Enter`・変更したファイル)・`diff_all`(`d`・全変更の diff)・`detail`(ログの `Enter`)・`checkout`(`Enter`)・`create_branch`(`c`)・`delete_branch`(`d`。`y` = `-d`、`!` = `-D`)・`branch_copy_name`(ブランチ画面の `y` メニューの `n`)・コミットの `y` メニュー(`s` 短いハッシュ・`h` 完全なハッシュ・`t` 件名・`m` メッセージ・`a` 作者・`d` 日付)。jj: `sync`(`s`= jj に作業コピーを取り込ませる。konoma が jj リポジトリに書き込む唯一の操作で、確認ダイアログ `[plugins.jj] confirm_sync` が先に出ます)。jj のブックマーク画面にあるのはコピーの操作だけで、`w` は何も起きません。書き込みの実行中はほかの操作のキーが隠れて終わるまで何も起きず、そのとき konoma を終了しようとすると先に確認が出ます。
- **Git グラフ**: `graph_all`(`a`= バックエンドの既定範囲でなく全リビジョンを表示。jj のみ。git にはこの切り替えがなく、グラフは選択中のブランチの履歴を新しい順に最大 400 コミットまで表示します)・`graph_set_base`(`s`)・`graph_clear_base`(`x`・git のみ)・`graph_detail`(`Enter`)・`graph_picker`(`b`= ブランチパネルを開く)。ブランチパネルの中: `picker_toggle`・`picker_all`・`picker_current`・`picker_up`・`picker_down`・`picker_apply`(キーはパネルの `?` ヘルプを参照)
- **Git ワークツリー**(ワークツリー画面 — `git worktree add` で作る**リンク**ワークツリーのこと。このページの他の箇所で言う「ワークツリー」= 未コミットの作業ツリーとは別概念): `goto_worktrees`(`w`・プロジェクトの画面から)・`/` でブランチ名/パスを絞り込み・`worktree_switch`(`Enter`: このタブの root(と `open_dir`)を選択ワークツリーへ切替)・`worktree_create`(`c`= ブランチ名の入力ダイアログを開く。新規/既存は自動判別で追加の質問はしません → 上の `[git] worktree_dir` の位置にメインワークツリーの隣として `git worktree add` し、このタブをそこへ切替)・`worktree_changes`(`d`= 選択ワークツリーの base ブランチからの diff。**コミット済みと未コミットをまとめて**表示します — ワークツリーで作業するエージェントは途中でコミットしてしまうことが多く、未コミットのみの diff だと空になるためです。base が解決できない/何も積み上がっていない場合は未コミットのみの diff にフォールバックします → 上の `graph_base_branches` 参照)。bare のメインワークツリー・見つからない(prunable な)もの・現在アクティブなものは切替を拒否します(理由は flash で表示。locked なワークツリーは、ほかと同じように切り替えられます)。`worktree_changes` は現在アクティブなものでも動きます。
- **タブ / アプリ**(`global`): `tab_new_after`(`t`=現在のタブの右隣に新規タブ)・`tab_new`(既定キー無し=末尾に新規タブを追加)・`toggle_tab_list`(`T`=タブ一覧。一覧内 `tab_list_close`=`d`・`tab_list_activate`=`Enter`)・`tab_prev`/`tab_next`(`[`/`]`)・`quit`(`Q`)・`toggle_help`(`?`)・`cancel`(`Esc`)。`tab_close` は既定キー無し(閉じるはツリーの `q`。`"w" = "tab_close"` で復活可)
- `noop`(別名 `disabled`)は既定の割当を消します。

昔のキーに戻すには、その操作を割り当てます。たとえば旧タブキーは `[keys.global]` に `"I" = "tab_new_after"` と `"t" = "tab_new"`、ツリーの旧 `o` と `s` は
`[keys.tree]` に `"o" = "open_git_view"` と `"s" = "open_sort_menu"`。操作の名前はどれも変わっていません。

重要な既定を壊す衝突設定 — メニューを開くキー(`y`・`,`・`Space`)を文脈が操作に割り当てる、または文脈が `global` のキーを別の用途に取る
(変更は `[keys.global]` に書く) — は起動時に検知され、フッターで通知して既定に戻します。壊れた設定で UI が
使えなくなることはありません。

パスコピーには `[keys]` 直下の後方互換エイリアス(`copy_name`・`copy_relative`・`copy_full`・`copy_parent`)もあります。
`copy_prefix` は無視されます(接頭辞は `y` に固定)。

## データファイル

| パス | 内容 |
|---|---|
| `~/.config/konoma/config.toml` | この設定。 |
| `~/.config/konoma/bookmarks.toml` | グローバル(大文字)ブックマーク — 絶対パス。 |
| `~/.config/konoma/bookmarks/<dir>.toml` | ローカル(小文字)ブックマーク。起動ディレクトリごとに1ファイル。 |
| `~/.config/konoma/sessions/<dir>.toml` | タブセッション(`restore_tabs`)。起動ディレクトリごとに1ファイル。 |
| `~/.cache/konoma/remote-images/` | Markdown 内リモート画像のキャッシュ。 |

## フォントと端末の要件

- **画像 / SVG / Mermaid / LaTeX 数式 / 動画サムネイル / PDF** は、グラフィック
  プロトコルを話す端末なら**実ピクセル**で描かれます — **kitty graphics**
  (Ghostty・kitty・WezTerm・Konsole)・**iTerm2**・**sixel**。konoma は kitty 向けに
  自前の圧縮転送を持つので、kitty 系がいちばん速く出ます。それ以外の端末では
  **ハーフブロックの近似表示**に落ちます(粗いですが映ります)。テキスト系の
  プレビュー(Markdown・コード・git diff・CSV・表)はどの端末でも完全に動きます。
- **アイコン**(`ui.icons = true`・既定)には Nerd Font グリフが必要:
  端末のフォールバックに `Symbols Nerd Font Mono` を足すか、NF 内蔵フォント
  (HackGen Console NF・UDEV Gothic NF …)を使用。無ければ `ui.icons = false`。
- **任意ツール**: `ffmpegthumbnailer`/`ffmpeg`(konoma 自身がデコードできない
  動画=VP9・AV1・旧世代コーデック・`.avi` のサムネイル)・`git` +
  `lazygit`(git スイート/外部ツール)。PDF・画像・SVG・Markdown・Mermaid・
  LaTeX 数式・CSV・`.mp4`/`.m4v`/`.mov` と `.mkv`/`.webm` の H.264/HEVC 動画
  サムネイルは**追加インストールが一切不要**で、純 Rust で描画されます。
  すべて不在時は安全に降格します。
