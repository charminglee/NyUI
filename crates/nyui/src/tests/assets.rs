use std::borrow::Cow;

use crate::CompositeAssets;
use crate::gpui::assets::IconName;
use crate::gpui::{self, AssetSource, Result, SharedString};

struct Custom;

impl AssetSource for Custom {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "bad" {
            return Err(std::io::Error::other("读取失败").into());
        }
        Ok((path == IconName::Check.path().as_ref()).then_some(Cow::Borrowed(b"custom")))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(vec![IconName::Check.path(), "icons/custom.svg".into()])
    }
}

#[gpui::test]
fn assets_prioritize_custom_and_preserve_load_errors() {
    let source = CompositeAssets::with_custom(Custom);
    assert_eq!(
        source.load(&IconName::Check.path()).unwrap().unwrap().as_ref(),
        b"custom"
    );
    let path = IconName::Plus.path();
    assert_eq!(
        source.load(&path).unwrap(),
        CompositeAssets::builtin().load(&path).unwrap()
    );
    assert_eq!(source.load("bad").unwrap_err().to_string(), "读取失败");
    let names = source.list("icons/").unwrap();
    assert_eq!(names.iter().filter(|n| **n == IconName::Check.path()).count(), 1);
    assert!(names.contains(&path));
    assert!(names.contains(&"icons/custom.svg".into()));
}
