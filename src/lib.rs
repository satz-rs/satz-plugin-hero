//! Static component supply. All page-specific data stays in Tera.
use satz_wit::bindings::components::{ComponentBundle, Context, File, Guest, Problem, Template};
use sha2::{Digest, Sha256};

satz_wit::embed_manifest!();
struct Component;

impl Guest for Component {
    fn supply_components(_: Context) -> Result<ComponentBundle, Problem> {
        let bytes = include_bytes!("../assets/hero.css");
        Ok(ComponentBundle {
            templates: vec![Template {
                name: "components/hero.html".into(),
                source: include_str!("../templates/hero.html").into(),
            }],
            assets: vec![File {
                path: "components/hero.css".into(),
                media_type: "text/css".into(),
                bytes: bytes.to_vec(),
                digest: format!("{:x}", Sha256::digest(bytes)),
            }],
        })
    }
}
// Check the typed entry point on native builds too.
const _: fn(Context) -> Result<ComponentBundle, Problem> = Component::supply_components;
satz_wit::export_capabilities!(@typed Component);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplies_the_hero_partial_and_its_stylesheet_without_grants() {
        let bundle = Component::supply_components(Context {
            settings: None,
            resources: None,
        })
        .expect("component");
        assert_eq!(bundle.templates.len(), 1);
        assert_eq!(bundle.assets.len(), 1);
        let template = &bundle.templates[0];
        assert_eq!(template.name, "components/hero.html");
        assert!(template.source.contains("extra.page.hero.title"));
        assert!(template.source.contains("theme:components/hero.css"));

        let asset = &bundle.assets[0];
        assert_eq!(asset.path, "components/hero.css");
        assert_eq!(asset.media_type, "text/css");
        assert_eq!(asset.digest, format!("{:x}", Sha256::digest(&asset.bytes)));
        let css = std::str::from_utf8(&asset.bytes).expect("UTF-8 stylesheet");
        for variant in ["centered", "split", "full-width", "fullscreen", "minimal"] {
            assert!(css.contains(&format!(".hero-{variant}")), "{variant}");
        }
    }
}
