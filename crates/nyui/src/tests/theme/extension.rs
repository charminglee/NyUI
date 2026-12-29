use crate::gpui;
use crate::theme::{ThemeBuilder, ThemeExtension};

#[derive(Clone, PartialEq, Debug)]
struct Tone(f32);
impl ThemeExtension for Tone {
    fn blend(&self, target: &Self, t: f32) -> Self {
        Self(self.0 + (target.0 - self.0) * t)
    }
}

#[gpui::test]
fn extension_interpolates_matching_types_and_switches_unmatched_at_halfway() {
    let a = ThemeBuilder::light("a").extension(Tone(0.)).build();
    let b = ThemeBuilder::dark("b").extension(Tone(8.)).build();
    let c = ThemeBuilder::dark("c").build();
    assert_eq!(a.extensions.blend(&b.extensions, 0.25).get::<Tone>(), Some(&Tone(2.)));
    assert!(a.extensions.blend(&c.extensions, 0.49).get::<Tone>().is_some());
    assert!(a.extensions.blend(&c.extensions, 0.5).get::<Tone>().is_none());
    assert!(c.extensions.blend(&a.extensions, 0.49).get::<Tone>().is_none());
    assert!(c.extensions.blend(&a.extensions, 0.5).get::<Tone>().is_some());
}
