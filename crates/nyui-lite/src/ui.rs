use nyui_tokens::{Color, Shadow, ThemeTokens, TypeStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageId(pub u64);

pub type Point = (f32, f32);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width:  f32,
    pub height: f32,
}

impl Size {
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x:      f32,
    pub y:      f32,
    pub width:  f32,
    pub height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(self, (x, y): Point) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }

    pub fn inset(self, n: f32) -> Self {
        Self::new(
            self.x + n,
            self.y + n,
            (self.width - 2. * n).max(0.),
            (self.height - 2. * n).max(0.),
        )
    }

    pub fn offset(self, (x, y): Point) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            ..self
        }
    }

    pub fn intersection(self, r: Self) -> Self {
        let x = self.x.max(r.x);
        let y = self.y.max(r.y);
        Self::new(
            x,
            y,
            ((self.x + self.width).min(r.x + r.width) - x).max(0.),
            ((self.y + self.height).min(r.y + r.height) - y).max(0.),
        )
    }
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Length {
    #[default]
    Hug,
    Fixed(f32),
    Fill(f32),
    MinMax {
        min: f32,
        max: f32,
    },
    FillLine {
        min_width: f32,
    },
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    Body,
    Display,
    Mono,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFit {
    Contain,
    Cover,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub content:    String,
    pub family:     String,
    pub style:      TypeStyle,
    pub color:      Color,
    pub horizontal: Align,
    pub vertical:   Align,
    pub wrap:       bool,
}

impl Text {
    pub fn new(theme: &ThemeTokens, content: impl Into<String>) -> Self {
        Self {
            content:    content.into(),
            family:     theme.typography.family.clone(),
            style:      theme.typography.body,
            color:      theme.colors.text,
            horizontal: Align::Start,
            vertical:   Align::Center,
            wrap:       false,
        }
    }

    pub fn font(mut self, theme: &ThemeTokens, role: FontRole) -> Self {
        self.family = match role {
            FontRole::Body => &theme.typography.family,
            FontRole::Display => &theme.typography.display_family,
            FontRole::Mono => &theme.typography.mono_family,
        }
        .clone();
        self
    }

    pub fn style(mut self, style: TypeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn weight(mut self, weight: f32) -> Self {
        self.style.weight = weight.clamp(100., 900.);
        self
    }

    pub fn align(mut self, horizontal: Align, vertical: Align) -> Self {
        self.horizontal = horizontal;
        self.vertical = vertical;
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn node(self) -> Node {
        Node::new(Kind::Text(self))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    Rounded(Rect, f32, Color, Option<f32>),
    Path(Vec<Point>, Color, Option<f32>),
    Circle(Point, f32, Color),
    Arc {
        center: Point,
        radius: f32,
        start:  f32,
        sweep:  f32,
        color:  Color,
        width:  f32,
    },
    Text(Rect, Text),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Painter(pub(crate) Vec<Shape>);

impl Painter {
    pub fn fill_rounded_rect(&mut self, rect: Rect, radius: f32, color: Color) {
        self.0.push(Shape::Rounded(rect, radius, color, None));
    }

    pub fn stroke_rounded_rect(&mut self, rect: Rect, radius: f32, color: Color, width: f32) {
        self.0.push(Shape::Rounded(rect, radius, color, Some(width)));
    }

    pub fn line(&mut self, start: Point, end: Point, color: Color, width: f32) {
        self.polyline(&[start, end], color, width);
    }

    pub fn polyline(&mut self, points: &[Point], color: Color, width: f32) {
        self.0.push(Shape::Path(points.to_vec(), color, Some(width)));
    }

    pub fn polygon(&mut self, points: &[Point], color: Color) {
        self.0.push(Shape::Path(points.to_vec(), color, None));
    }

    /// 弧度制，零度向右，正向为顺时针。
    pub fn arc(&mut self, center: Point, radius: f32, start: f32, sweep: f32, color: Color, width: f32) {
        self.0.push(Shape::Arc {
            center,
            radius,
            start,
            sweep,
            color,
            width,
        });
    }

    pub fn circle(&mut self, center: Point, radius: f32, color: Color) {
        self.0.push(Shape::Circle(center, radius, color));
    }

    pub fn text(&mut self, rect: Rect, text: Text) {
        self.0.push(Shape::Text(rect, text));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    pub background: Option<Color>,
    pub border:     Option<(f32, Color)>,
    pub radius:     Option<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    Container,
    Row,
    Column,
    Wrap,
    Overlay,
    Text(Text),
    Image(ImageId, ImageFit, f32),
    Canvas(Painter),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub(crate) kind:     Kind,
    pub(crate) children: Vec<Node>,
    pub(crate) width:    Length,
    pub(crate) height:   Length,
    pub(crate) padding:  Point,
    pub(crate) gap:      f32,
    pub(crate) main:     Align,
    pub(crate) cross:    Align,
    pub(crate) offset:   Point,
    pub(crate) style:    Style,
    pub(crate) hover:    Style,
    pub(crate) pressed:  Style,
    pub(crate) shadows:  Vec<Shadow>,
    pub(crate) action:   Option<ActionId>,
    pub(crate) drag:     bool,
}

impl Node {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            children: Vec::new(),
            width: Length::Hug,
            height: Length::Hug,
            padding: (0., 0.),
            gap: 0.,
            main: Align::Start,
            cross: Align::Start,
            offset: (0., 0.),
            style: Style::default(),
            hover: Style::default(),
            pressed: Style::default(),
            shadows: Vec::new(),
            action: None,
            drag: false,
        }
    }

    pub fn container() -> Self {
        Self::new(Kind::Container)
    }

    pub fn row() -> Self {
        Self::new(Kind::Row)
    }

    pub fn column() -> Self {
        Self::new(Kind::Column)
    }

    pub fn wrap() -> Self {
        Self::new(Kind::Wrap)
    }

    pub fn overlay() -> Self {
        Self::new(Kind::Overlay)
    }

    pub fn image(id: ImageId, fit: ImageFit, opacity: f32) -> Self {
        Self::new(Kind::Image(id, fit, opacity.clamp(0., 1.)))
    }

    pub fn canvas(width: f32, height: f32, paint: impl FnOnce(&mut Painter)) -> Self {
        let mut painter = Painter::default();
        paint(&mut painter);
        Self::new(Kind::Canvas(painter)).size(width, height)
    }

    pub fn child(mut self, child: Node) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item=Node>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        self.width(Length::Fixed(width)).height(Length::Fixed(height))
    }

    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }

    pub fn padding(mut self, x: f32, y: f32) -> Self {
        self.padding = (x.max(0.), y.max(0.));
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.);
        self
    }

    pub fn align(mut self, main: Align, cross: Align) -> Self {
        self.main = main;
        self.cross = cross;
        self
    }

    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = (x, y);
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.style.background = Some(color);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.style.radius = Some(radius);
        self
    }

    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.style.border = Some((width, color));
        self
    }

    pub fn shadows(mut self, shadows: impl IntoIterator<Item=Shadow>) -> Self {
        self.shadows = shadows.into_iter().collect();
        self
    }

    pub fn hover(mut self, style: Style) -> Self {
        self.hover = style;
        self
    }

    pub fn pressed(mut self, style: Style) -> Self {
        self.pressed = style;
        self
    }

    pub fn on_click(mut self, id: ActionId) -> Self {
        self.action = Some(id);
        self
    }

    pub fn drag_handle(mut self, drag: bool) -> Self {
        self.drag = drag;
        self
    }
}
