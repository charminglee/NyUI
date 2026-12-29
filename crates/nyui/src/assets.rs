use std::borrow::Cow;
use std::collections::HashSet;

use gpui_kit::assets::AllAssets;
use gpui_kit::{AssetSource, Result, SharedString};

pub struct CompositeAssets<A=()>(A);

impl CompositeAssets {
    pub fn builtin() -> Self {
        Self(())
    }
}

impl<A: AssetSource> CompositeAssets<A> {
    pub fn with_custom(custom: A) -> Self {
        Self(custom)
    }
}

impl<A: AssetSource> AssetSource for CompositeAssets<A> {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match self.0.load(path)? {
            None => AllAssets.load(path),
            custom => Ok(custom),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut names = self.0.list(path)?;
        names.extend(AllAssets.list(path)?);
        let mut seen = HashSet::new();
        names.retain(|name| seen.insert(name.clone()));
        Ok(names)
    }
}
