//! Where a node lands when it is added from a dropped wire.
//!
//! The rules are pure and work on a [`Document`], so they are tested with no
//! window. The caller opens the gesture; everything here joins it.

use graph::{Document, Point, PortRecord, TypeName, try_connect};

use crate::layout::{Side, card_rect, port_slots};

/// Gap kept between a placed card and its neighbours, canvas px.
pub const PLACE_GAP: f32 = 24.0;

/// Connect a fresh node to the wire end it was picked for.
///
/// From an output: the first input that the connect rules accept. When no
/// input accepts, a wireable parameter of that type becomes a port, and a code
/// node's first argument takes the type. From an input: the node's output.
/// Returns the port of the new node that got the wire, and its side.
pub fn connect_new(
    doc: &mut Document,
    id: &str,
    from: Option<&(String, String)>,
    to: Option<&(String, String)>,
) -> Option<(String, Side)> {
    if let Some((from_node, from_port)) = from {
        if let Some(port) = first_accepting_input(doc, from_node, from_port, id) {
            doc.connect(from_node, from_port, id, &port).ok()?;
            return Some((port, Side::In));
        }
        let ty = graph::output_types(doc.graph(), from_node)
            .into_iter()
            .next()?;
        let node = doc.graph().node(id)?.clone();
        let def = node.def()?;
        // A wireable parameter that takes this type becomes the port.
        if let Some(param) = def
            .params
            .iter()
            .find(|param| param.wireable && param.wire_types.contains(&ty))
        {
            doc.set_wired(id, param.name, true);
            if let Some(port) = first_accepting_input(doc, from_node, from_port, id) {
                doc.connect(from_node, from_port, id, &port).ok()?;
                return Some((port, Side::In));
            }
        }
        // A code node's first argument takes the type of the wire.
        if def.inputs_are_user {
            let mut inputs = node.input_ports();
            if let Some(first) = inputs.first_mut() {
                first.accepts = vec![ty];
            } else {
                inputs.push(PortRecord {
                    name: "value".into(),
                    accepts: vec![ty],
                    multi: false,
                });
            }
            doc.set_python_inputs(id, inputs);
            if let Some(port) = first_accepting_input(doc, from_node, from_port, id) {
                doc.connect(from_node, from_port, id, &port).ok()?;
                return Some((port, Side::In));
            }
        }
        return None;
    }
    if let Some((to_node, to_port)) = to {
        let output = doc.graph().node(id)?.output_ports();
        for port in output {
            if try_connect(doc.graph(), id, &port.name, to_node, to_port).is_ok() {
                doc.connect(id, &port.name, to_node, to_port).ok()?;
                return Some((port.name, Side::Out));
            }
        }
    }
    None
}

fn first_accepting_input(doc: &Document, from: &str, from_port: &str, id: &str) -> Option<String> {
    doc.graph()
        .node(id)?
        .input_ports()
        .into_iter()
        .find(|port| try_connect(doc.graph(), from, from_port, id, &port.name).is_ok())
        .map(|port| port.name)
}

/// Move a fresh node so its connected port sits on the drop point, then push
/// it down until its card overlaps no other card. A node with no wire puts
/// its title under the pointer.
pub fn place_new(doc: &mut Document, id: &str, at: Point, anchor: Option<(&str, Side)>) {
    let Some(node) = doc.graph().node(id).cloned() else {
        return;
    };
    let current = node.position_point();
    let target_slot = anchor.and_then(|(name, side)| {
        port_slots(&node)
            .into_iter()
            .find(|slot| slot.name == name && slot.side == side)
    });
    let mut origin = match target_slot {
        Some(slot) => Point::new(
            current.x + (at.x - slot.center.x),
            current.y + (at.y - slot.center.y),
        ),
        None => Point::new(at.x - 24.0, at.y - 14.0),
    };
    origin = free_origin(doc, id, origin);
    let delta = Point::new(origin.x - current.x, origin.y - current.y);
    if delta.x != 0.0 || delta.y != 0.0 {
        doc.move_nodes(&[id.to_string()], delta, false);
    }
}

/// The first origin at or below `origin` where the card of `id` overlaps no
/// other card, with [`PLACE_GAP`] between them.
pub fn free_origin(doc: &Document, id: &str, origin: Point) -> Point {
    let Some(node) = doc.graph().node(id) else {
        return origin;
    };
    let (_, width, height) = card_rect(node);
    let others: Vec<(Point, f32, f32)> = doc
        .graph()
        .nodes
        .iter()
        .filter(|other| other.id != id)
        .map(card_rect)
        .collect();
    let mut y = origin.y;
    // Each step clears at least one card, so the loop is bounded by the
    // number of cards.
    for _ in 0..=others.len() {
        let hit = others.iter().find(|(pos, w, h)| {
            origin.x < pos.x + w + PLACE_GAP
                && origin.x + width + PLACE_GAP > pos.x
                && y < pos.y + h + PLACE_GAP
                && y + height + PLACE_GAP > pos.y
        });
        match hit {
            Some((pos, _, h)) => y = pos.y + h + PLACE_GAP,
            None => break,
        }
    }
    Point::new(origin.x, y)
}

/// Types the popover filters on: the features listed must be able to take
/// the wire once [`connect_new`] has run.
pub fn wire_type(doc: &Document, from: &str) -> Option<TypeName> {
    graph::output_types(doc.graph(), from).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot_of(doc: &Document, id: &str, name: &str, side: Side) -> Point {
        let node = doc.graph().node(id).unwrap();
        port_slots(node)
            .into_iter()
            .find(|slot| slot.name == name && slot.side == side)
            .unwrap()
            .center
    }

    #[test]
    fn a_node_from_an_output_puts_its_input_on_the_drop_point() {
        let mut doc = Document::new();
        let reader = doc.add_node("read_csv", Point::new(0.0, 0.0)).unwrap();
        let from = (reader.clone(), "out".to_string());
        let at = Point::new(420.0, 137.0);
        let id = doc.add_node("head", at).unwrap();
        let anchor = connect_new(&mut doc, &id, Some(&from), None).unwrap();
        place_new(&mut doc, &id, at, Some((&anchor.0, anchor.1)));
        let slot = slot_of(&doc, &id, &anchor.0, Side::In);
        assert!((slot.x - at.x).abs() < 0.01 && (slot.y - at.y).abs() < 0.01);
        assert_eq!(doc.graph().edges.len(), 1);
    }

    #[test]
    fn a_node_from_an_input_puts_its_output_on_the_drop_point() {
        let mut doc = Document::new();
        let sink = doc.add_node("merge", Point::new(600.0, 0.0)).unwrap();
        let to = (sink.clone(), "right".to_string());
        let at = Point::new(300.0, 90.0);
        let id = doc.add_node("read_csv", at).unwrap();
        let anchor = connect_new(&mut doc, &id, None, Some(&to)).unwrap();
        assert_eq!(anchor.1, Side::Out);
        place_new(&mut doc, &id, at, Some((&anchor.0, anchor.1)));
        let slot = slot_of(&doc, &id, &anchor.0, Side::Out);
        assert!((slot.x - at.x).abs() < 0.01 && (slot.y - at.y).abs() < 0.01);
        assert!(doc.graph().edges.iter().any(|edge| edge.to_port == "right"));
    }

    #[test]
    fn a_placed_node_moves_off_a_card_it_would_cover() {
        let mut doc = Document::new();
        let blocker = doc.add_node("head", Point::new(400.0, 96.0)).unwrap();
        let id = doc.add_node("query", Point::new(0.0, 0.0)).unwrap();
        place_new(&mut doc, &id, Point::new(424.0, 110.0), None);
        let placed = card_rect(doc.graph().node(&id).unwrap());
        let other = card_rect(doc.graph().node(&blocker).unwrap());
        let overlaps = placed.0.y < other.0.y + other.2 && placed.0.y + placed.2 > other.0.y;
        assert!(!overlaps, "placed {placed:?} other {other:?}");
        assert!(placed.0.y >= other.0.y + other.2 + PLACE_GAP - 0.01);
    }

    #[test]
    fn a_scalar_wire_gives_a_code_node_a_scalar_argument() {
        let mut doc = Document::new();
        let literal = doc.add_node("literal", Point::new(0.0, 0.0)).unwrap();
        let ty = wire_type(&doc, &literal);
        let from = (literal.clone(), "out".to_string());
        let code = doc.add_node("python", Point::new(300.0, 0.0)).unwrap();
        let anchor = connect_new(&mut doc, &code, Some(&from), None);
        assert!(anchor.is_some(), "literal {ty:?} should reach python");
        assert_eq!(doc.graph().edges.len(), 1);
    }
}
