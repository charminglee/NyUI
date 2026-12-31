use std::io;

use crate::ui::{ActionId, Align, Kind, Length, Node, Point, Rect, Size, Style, Text};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub bounds: Rect,
    pub action: Option<ActionId>,
    pub drag:   bool,
    pub index:  usize,
}

#[derive(Clone, Debug, Default)]
pub struct HitTree(pub Vec<Hit>);

impl HitTree {
    pub fn at(&self, point: Point) -> Option<Hit> {
        self.0.iter().rev().find(|hit| hit.bounds.contains(point)).copied()
    }
}

pub struct Layer<'a> {
    pub node:   &'a Node,
    pub bounds: Rect,
    pub clip:   Rect,
    pub index:  usize,
}

pub struct Layout<'a> {
    pub layers:     Vec<Layer<'a>>,
    pub hits:       HitTree,
    pub size:       Size,
    pub shadow_pad: f32,
}

struct Measured<'a> {
    node:     &'a Node,
    size:     Size,
    offset:   Point,
    children: Vec<Measured<'a>>,
}

impl Length {
    fn limit(self, available: f32) -> f32 {
        match self {
            Self::Fixed(v) => v,
            Self::MinMax { max, .. } => max.min(available),
            _ => available,
        }
        .max(0.)
    }

    fn resolve(self, natural: f32, available: f32) -> f32 {
        match self {
            Self::Hug => natural.min(available),
            Self::MinMax { min, max } => natural.max(min).min(max).min(available),
            _ => self.limit(available),
        }
        .max(0.)
    }
}

impl Align {
    fn position(self, spare: f32) -> f32 {
        match self {
            Self::Start => 0.,
            Self::Center => spare * 0.5,
            Self::End => spare,
        }
    }
}

type MeasureText<'a> = dyn FnMut(&Text, f32) -> io::Result<Size>+'a;

fn measure<'a>(node: &'a Node, available: Size, text: &mut MeasureText<'_>) -> io::Result<Measured<'a>> {
    let (px, py) = node.padding;
    let limit = Size::new(
        (node.width.limit(available.width) - 2. * px).max(0.),
        (node.height.limit(available.height) - 2. * py).max(0.),
    );
    let mut children = Vec::with_capacity(node.children.len());
    let natural = match &node.kind {
        Kind::Text(t) => text(t, limit.width)?,
        Kind::Row | Kind::Column => stack(node, limit, &mut children, text)?,
        Kind::Wrap => wrap(node, limit, &mut children, text)?,
        _ => {
            let mut size = Size::default();
            for child in &node.children {
                let item = measure(child, limit, text)?;
                size.width = size.width.max(item.size.width);
                size.height = size.height.max(item.size.height);
                children.push(item);
            }
            size
        },
    };
    let size = Size::new(
        node.width.resolve(natural.width + 2. * px, available.width),
        node.height.resolve(natural.height + 2. * py, available.height),
    );
    Ok(Measured {
        node,
        size,
        offset: (0., 0.),
        children,
    })
}

fn stack<'a>(
    node: &'a Node,
    limit: Size,
    children: &mut Vec<Measured<'a>>,
    text: &mut MeasureText<'_>,
) -> io::Result<Size> {
    let row = matches!(node.kind, Kind::Row);
    let axes = |s: Size| if row { (s.width, s.height) } else { (s.height, s.width) };
    let size = |main, cross| {
        if row {
            Size::new(main, cross)
        } else {
            Size::new(cross, main)
        }
    };
    let (main, cross) = axes(limit);
    let weight = |n: &Node| match if row { n.width } else { n.height } {
        Length::Fill(w) if w.is_finite() && w > 0. => w,
        _ => 0.,
    };
    let gap = node.gap * node.children.len().saturating_sub(1) as f32;
    let mut fixed = gap;
    let mut total = 0.;
    let mut measured = Vec::with_capacity(node.children.len());
    for child in &node.children {
        let w = weight(child);
        if w > 0. {
            total += w;
            measured.push(None);
        } else {
            let item = measure(child, limit, text)?;
            fixed += axes(item.size).0;
            measured.push(Some(item));
        }
    }
    let wrap_cross = matches!(if row { node.height } else { node.width }, Length::Hug);
    let stretches = |n: &Node| matches!(if row { n.height } else { n.width }, Length::Fill(_));
    let mut breadth: f32 = 0.;
    let mut cursor = 0.;
    for (child, measured) in node.children.iter().zip(measured) {
        let mut item = match measured {
            Some(item) => item,
            None => measure(child, size((main - fixed).max(0.) * weight(child) / total, cross), text)?,
        };
        item.offset = if row { (cursor, 0.) } else { (0., cursor) };
        let (length, child_cross) = axes(item.size);
        if !wrap_cross || !stretches(child) {
            breadth = breadth.max(child_cross);
        }
        cursor += length + node.gap;
        children.push(item);
    }
    if wrap_cross {
        // 自适应行高时，纵向分隔线等拉伸项跟随兄弟节点，不能撑满整个显示器。
        if breadth == 0. {
            breadth = children.iter().map(|item| axes(item.size).1).fold(0., f32::max);
        }
        for item in children.iter_mut().filter(|item| stretches(item.node)) {
            let (length, child_cross) = axes(item.size);
            if child_cross != breadth {
                let offset = item.offset;
                *item = measure(item.node, size(length, breadth), text)?;
                item.offset = offset;
            }
        }
    }
    Ok(size((cursor - node.gap).max(0.), breadth))
}

fn wrap<'a>(
    node: &'a Node,
    limit: Size,
    children: &mut Vec<Measured<'a>>,
    text: &mut MeasureText<'_>,
) -> io::Result<Size> {
    let (mut x, mut y, mut line) = (0., 0., 0.);
    let mut size = Size::default();
    for child in &node.children {
        let mut item = if let Length::FillLine { min_width } = child.width {
            if x > 0. && (limit.width - x < min_width || x >= limit.width) {
                x = 0.;
                y += line + node.gap;
                line = 0.;
            }
            measure(child, Size::new((limit.width - x).max(0.), limit.height), text)?
        } else {
            let item = measure(child, limit, text)?;
            if x > 0. && x + item.size.width > limit.width {
                x = 0.;
                y += line + node.gap;
                line = 0.;
            }
            item
        };
        item.offset = (x, y);
        line = f32::max(line, item.size.height);
        x += item.size.width;
        size.width = size.width.max(x);
        size.height = y + line;
        x += node.gap;
        children.push(item);
    }
    Ok(size)
}

impl<'a> Measured<'a> {
    fn arrange(self, origin: Point, clip: Rect, out: &mut Layout<'a>) {
        let node = self.node;
        let bounds = Rect::new(origin.0, origin.1, self.size.width, self.size.height);
        let visible = bounds.intersection(clip);
        if visible.width <= 0. || visible.height <= 0. {
            return;
        }
        for shadow in node.shadows.iter().filter(|s| !s.inset) {
            let reach = shadow.blur_radius.max(0.) + shadow.spread_radius;
            let area = visible.offset(shadow.offset).inset(-reach);
            out.shadow_pad = out
                .shadow_pad
                .max(-area.x)
                .max(-area.y)
                .max(area.x + area.width - out.size.width)
                .max(area.y + area.height - out.size.height);
        }
        let index = out.layers.len();
        out.layers.push(Layer {
            node,
            bounds,
            clip,
            index,
        });
        if node.action.is_some() || node.drag || node.hover != Style::default() || node.pressed != Style::default() {
            out.hits.0.push(Hit {
                bounds: visible,
                action: node.action,
                drag: node.drag,
                index,
            });
        }
        let (px, py) = node.padding;
        let (w, h) = (bounds.width - 2. * px, bounds.height - 2. * py);
        let last = self.children.last();
        let used = last.map_or((0., 0.), |m| (m.offset.0 + m.size.width, m.offset.1 + m.size.height));
        for child in self.children {
            let (dx, dy) = match node.kind {
                Kind::Row => (
                    node.main.position(w - used.0),
                    node.cross.position(h - child.size.height),
                ),
                Kind::Column => (
                    node.cross.position(w - child.size.width),
                    node.main.position(h - used.1),
                ),
                Kind::Wrap => (0., 0.),
                _ => (
                    node.main.position(w - child.size.width),
                    node.cross.position(h - child.size.height),
                ),
            };
            let x = origin.0 + px + child.offset.0 + dx + child.node.offset.0;
            let y = origin.1 + py + child.offset.1 + dy + child.node.offset.1;
            child.arrange((x, y), visible, out);
        }
    }
}

/// 以 DIP 度量。文本回调接收排版可用宽度，布局与命中共享同一套裁剪边界。
pub fn layout(
    root: &Node,
    available: Size,
    mut text: impl FnMut(&Text, f32) -> io::Result<Size>,
) -> io::Result<Layout<'_>> {
    let measured = measure(root, available, &mut text)?;
    let size = measured.size;
    let mut out = Layout {
        size,
        shadow_pad: 0.,
        layers: Vec::new(),
        hits: HitTree::default(),
    };
    measured.arrange((0., 0.), Rect::new(0., 0., size.width, size.height), &mut out);
    out.shadow_pad = out.shadow_pad.ceil();
    Ok(out)
}
