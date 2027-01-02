# Satz Hero

Add an introduction above a Satz article. Each page can set its own title,
description, link and image. The plugin supplies a Tera partial and a
stylesheet in one Wasm file. Pages without hero metadata stay unchanged.

## Installation

Start with a Satz site that has a layout and a visual theme.
[Verify a release](#verify-a-release) or [build a local module](#local-module).
Both methods set `MODULE`. From your site root, run

```sh
satz plugins install --local "$MODULE"
```

Append this table to `satz.toml`, using the version printed by the installer.

```toml
[[plugins]]
tag = "installed_source"
[plugins.value.key]
tag = "local"
value = { name = "satz-plugin-hero", version = "0.1.0" }
```

## Place the hero

For the Sidebar layout, create `templates/@satz-sidebar-layout/article.html`.

```jinja
{% extends "@satz-sidebar-layout/article.html" %}
{% block hero %}{% include "components/hero.html" %}{% endblock %}
```

If you already override this template, add just the block. For another
layout, use its name in both the directory and the `extends` line. In a
custom layout, include `components/hero.html` where the introduction belongs.

## Write a page

Set `extra.hero` in the Markdown front matter. This example uses a project
image at `assets/terminal.svg` and an installation guide at `guides/install/`.
Replace those paths with your own, or omit `image`, `alt` and `link` to
start with text alone.

```yaml
---
title: Ferrule
extra:
  hero:
    variant: split
    title: Your notes, on every device. No server.
    description: Keep a folder of plain-text notes in sync across devices.
    link: {title: Install Ferrule, path: guides/install/}
    image: project:assets/terminal.svg
    alt: A terminal running ferrule sync, listing three devices and two files sent.
---
```

Only `extra.hero.title` is required for a hero. The display title leaves your
article's H1 intact. Give each link a title and a site-relative path without
a leading slash. The template prepends `site.base_path`. Pair each image
with alternative text, using `alt: ""` for a decorative image.

| Variant | Presentation |
| --- | --- |
| `centered` | Centered text and image, the default |
| `split` | Text beside the image at widths of 48rem or more, stacked below that |
| `full-width` | Banner spanning the container, with inset text |
| `minimal` | Smaller title on a transparent background |
| `fullscreen` | Centered content filling at least one small viewport height |

Run `satz build` and preview the page with `satz serve`. Try a narrow window
to check the image and link. A custom theme can set `--satz-surface` and
`--satz-fg` to control the hero background and text colors.

## Local module

From this checkout, run

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
dir="${CARGO_TARGET_DIR:-$PWD/target}/wasm32-unknown-unknown/release"
export MODULE="$(cd "$dir" && pwd)/satz-plugin-hero.wasm"
cp "$dir/satz_plugin_hero.wasm" "$MODULE"
```

Cargo may hard-link the output. The copy gives Satz a standalone file to install.

## Verify a release

The signature and build attestation cover `satz-plugin-hero.wasm`.
Unpack the download before verification. Only install the module after
both checks pass. The same signature works on the installed bytes.

Use GitHub CLI and Cosign in an empty directory. Set `TAG` to the release tag
and `COMMIT` to the full commit ID you reviewed. Stop if either check fails.

```sh
set -eu
: "${TAG:?Set the reviewed release tag}" "${COMMIT:?Set the reviewed commit ID}"
repo=satz-rs/satz-plugin-hero
workflow="$repo/.github/workflows/artifacts.yml"
file=satz-plugin-hero.wasm
assets=$(gh release view "$TAG" --repo "$repo" --json assets --jq '.assets[].name')
download="$file"
if printf '%s\n' "$assets" | grep -Fxq "$file.gz"; then download="$file.gz"; fi
gh release download "$TAG" --repo "$repo" -p "$download" -p "$file.sigstore.json"
if [ "$download" != "$file" ]; then gzip -dk "$download"; fi
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity "https://github.com/$workflow@refs/tags/$TAG" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com "$file"
gh attestation verify "$file" --repo "$repo" \
  --signer-workflow "$workflow" --source-ref "refs/tags/$TAG" \
  --source-digest "$COMMIT" --deny-self-hosted-runners
sha256sum "$download"
export MODULE="$PWD/$file"
```

## Project

[Contributing](CONTRIBUTING.md) · [Accessibility](ACCESSIBILITY.md) ·
[Security](SECURITY.md) · [Code of conduct](CODE_OF_CONDUCT.md)

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
