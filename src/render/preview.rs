//! Local preview page. Not part of the README: open it in a browser to check
//! every piece on GitHub's light and dark surface before pushing.

use crate::svg::esc;

use super::Image;

pub fn render(images: &[&Image]) -> String {
    let mut cards = String::new();
    for image in images {
        let img = format!(
            r#"<img src="{src}" alt="{alt}" />"#,
            src = esc(&image.file),
            alt = esc(&image.alt)
        );
        let content = match image.href.as_deref().filter(|h| !h.trim().is_empty()) {
            Some(href) => format!(
                r#"<a href="{href}" target="_blank" rel="noopener noreferrer">{img}</a>"#,
                href = esc(href)
            ),
            None => img,
        };
        cards.push_str(&format!(
            r#"<section>
  <h2>{file}</h2>
  <div class="stage">{content}</div>
</section>
"#,
            file = esc(&image.file),
        ));
    }

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>neteumbra · stage preview</title>
<style>
  :root {{
    color-scheme: dark;
    --page: #1e1d29;
    --panel: #272633;
    --ink: #ecd7b8;
    --muted: #b0a398;
    --line: rgba(236,215,184,.12);
    --accent: #a9b39c;
  }}
  :root[data-theme="light"] {{
    color-scheme: light;
    --page: #f2ede3;
    --panel: #fff9ef;
    --ink: #1e1e2c;
    --muted: #6b625c;
    --line: rgba(30,30,44,.14);
    --accent: #5c6e52;
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    padding: 32px clamp(16px, 5vw, 64px) 80px;
    background: var(--page);
    color: var(--ink);
    font: 14px/1.6 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  }}
  header {{
    position: sticky; top: 0; z-index: 2;
    display: flex; align-items: center; gap: 16px; flex-wrap: wrap;
    padding: 14px 0; margin-bottom: 8px;
    background: linear-gradient(var(--page) 80%, transparent);
    border-bottom: 1px solid var(--line);
  }}
  header h1 {{ margin: 0; font-size: 15px; letter-spacing: 2px; }}
  header span {{ color: var(--muted); }}
  button {{
    margin-left: auto; cursor: pointer;
    background: transparent; color: var(--accent);
    border: 1px solid var(--accent); border-radius: 6px;
    padding: 6px 12px; font: inherit; letter-spacing: 1px;
  }}
  main {{ max-width: 1000px; margin: 0 auto; }}
  section {{ margin: 34px 0 0; }}
  h2 {{
    margin: 0 0 8px; font-size: 10px; font-weight: 600;
    letter-spacing: 1.6px; color: var(--muted); text-transform: uppercase;
  }}
  .stage {{
    display: flex; justify-content: center;
    padding: 10px; border: 1px dashed var(--line); border-radius: 10px;
  }}
  .stage a {{ display: inline-flex; max-width: 100%; }}
  .stage img {{ max-width: 100%; height: auto; }}
  .note {{ color: var(--muted); margin: 0 0 24px; }}
</style>
</head>
<body>
<header>
  <h1>NETEUMBRA · STAGE</h1>
  <span>generated preview</span>
  <button type="button" id="theme">LIGHT / DARK</button>
</header>
<main>
  <p class="note">Both GitHub themes are simulated here. The SVGs are self-contained: no webfonts, no scripts, no remote assets.</p>
{cards}</main>
<script>
  const root = document.documentElement;
  document.getElementById('theme').addEventListener('click', () => {{
    root.dataset.theme = root.dataset.theme === 'light' ? 'dark' : 'light';
  }});
</script>
</body>
</html>
"#
    )
}
