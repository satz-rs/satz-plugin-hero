mod host;

use host::bindings::*;
use sha2::{Digest, Sha256};

#[test]
fn supplies_the_page_hero_and_its_variant_styles_without_grants() {
    let (mut store, plugin) = host::load();
    let context = Context {
        settings: None,
        resources: None,
    };
    let bundle = plugin
        .call_supply_components(&mut store, &context)
        .expect("call supply-components")
        .expect("supply the hero without grants");

    let [hero] = bundle.templates.as_slice() else {
        panic!("expected one hero template");
    };
    assert_eq!(hero.name, "components/hero.html");
    for field in [
        "title",
        "description",
        "link.path",
        "link.title",
        "image",
        "alt",
        "variant",
    ] {
        assert!(
            hero.source.contains(&format!("extra.page.hero.{field}")),
            "missing hero field {field}"
        );
    }
    assert!(hero.source.contains("site.base_path"));

    let [style] = bundle.assets.as_slice() else {
        panic!("expected one hero stylesheet");
    };
    assert_eq!(style.path, "components/hero.css");
    assert_eq!(style.media_type, "text/css");
    assert!(hero.source.contains(&format!("theme:{}", style.path)));
    assert_eq!(style.digest, format!("{:x}", Sha256::digest(&style.bytes)));
    let css = str::from_utf8(&style.bytes).expect("UTF-8 hero stylesheet");
    for variant in ["centered", "split", "full-width", "minimal", "fullscreen"] {
        assert!(
            css.contains(&format!(".hero-{variant}")),
            "missing styles for {variant}"
        );
    }
}
