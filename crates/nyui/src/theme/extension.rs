use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::rc::Rc;

pub trait ThemeExtension: Clone+'static {
    fn blend(&self, target: &Self, t: f32) -> Self;
}

trait ErasedExtension {
    fn as_any(&self) -> &dyn Any;
    fn blend_erased(&self, target: &dyn ErasedExtension, t: f32) -> Rc<dyn ErasedExtension>;
}

impl<T: ThemeExtension> ErasedExtension for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn blend_erased(&self, target: &dyn ErasedExtension, t: f32) -> Rc<dyn ErasedExtension> {
        let target = target
            .as_any()
            .downcast_ref::<T>()
            .expect("同一 TypeId 的主题扩展必须同型");
        Rc::new(self.blend(target, t))
    }
}

#[derive(Clone, Default)]
pub struct ExtensionMap(HashMap<TypeId, Rc<dyn ErasedExtension>>);

impl ExtensionMap {
    pub fn insert<T: ThemeExtension>(&mut self, value: T) {
        self.0.insert(TypeId::of::<T>(), Rc::new(value));
    }

    pub fn get<T: ThemeExtension>(&self) -> Option<&T> {
        self.0.get(&TypeId::of::<T>())?.as_any().downcast_ref()
    }

    pub fn blend(&self, target: &Self, t: f32) -> Self {
        let mut frame = if t < 0.5 { self.clone() } else { target.clone() };
        for (id, source) in &self.0 {
            if let Some(dest) = target.0.get(id) {
                frame.0.insert(*id, source.blend_erased(dest.as_ref(), t));
            }
        }
        frame
    }
}
