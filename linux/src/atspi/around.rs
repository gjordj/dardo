//! What is around an element and says what it is for: the dialog it sits in, a
//! name to go by. An "OK" under "Delete Report 12?" deletes.

use std::collections::HashMap;

use dardo_console::plan::Mapping;
use dardo_console::privacy::{AxNode, ProcessProbe, TargetBinding, dialog_text};

use super::roles::{ROLE_APPLICATION, is_dialog, is_page, is_secure};
use super::{NodeInfo, ObjRef, Source, Walk, describe, some};

/// How far out from an element its window is, at most.
const PARENTS: usize = 64;
/// How far out from it the group that names it is looked for.
const NAMES: usize = 12;
/// Elements of a dialog that are looked at for its text.
const PARTS: usize = 80;

/// An element, and what it says of itself.
pub type Said = (ObjRef, NodeInfo);

/// The element and what it is in, out to its window. `None`: it does not get
/// there, and who knows what is around it then. What is part of a password
/// field counts as that field.
pub fn outwards(src: &mut dyn Source, from: &ObjRef) -> Option<Vec<Said>> {
    let mut chain: Vec<Said> = vec![];
    let mut next = Some(from.clone());
    while let Some(here) = next {
        if chain.len() == PARENTS || chain.iter().any(|(there, _)| *there == here) {
            return None;
        }
        let info = src.info(&here).ok()?;
        if info.role == ROLE_APPLICATION {
            break;
        }
        next = src.parent(&here).ok()?;
        chain.push((here, info));
    }
    let field = chain
        .iter()
        .rposition(|(_, info)| is_secure(info.role, &info.role_name));
    Some(chain.split_off(field.unwrap_or(0)))
}

/// The first of a chain as the brain is told of it.
pub fn tell(
    src: &mut dyn Source,
    probe: &dyn ProcessProbe,
    chain: &[Said],
    owner: TargetBinding,
    area: Option<[i32; 4]>,
    picture: &Mapping,
) -> Option<AxNode> {
    let ((_, info), around) = chain.split_first()?;
    let rect = area.map_or([0; 4], |area| picture.to_picture(area.map(f64::from)));
    let mut node = describe(info, owner, rect);
    if node.title.is_none() && node.label.is_none() {
        node.label = name_around(around);
    }
    let dialog = around.iter().find(|(_, info)| is_dialog(info.role, &info.role_name));
    if let Some((dialog, _)) = dialog {
        node.in_dialog = some(&words(src, probe, dialog, owner, picture)?);
    }
    Some(node)
}

/// Of the nearest group that has one.
fn name_around(around: &[Said]) -> Option<String> {
    let groups = around.iter().take(NAMES).map(|(_, info)| info);
    let mut groups = groups.take_while(|info| !is_page(info.role));
    groups.find_map(|info| some(&info.name).or_else(|| some(&info.description)))
}

/// The title of a dialog and what it says, but not what is written in it.
fn words(
    src: &mut dyn Source,
    probe: &dyn ProcessProbe,
    dialog: &ObjRef,
    owner: TargetBinding,
    picture: &Mapping,
) -> Option<String> {
    let mut walk = Walk {
        src,
        target: owner,
        probe,
        buses: HashMap::from([(dialog.bus.clone(), true)]),
        picture: *picture,
        reads_fields: false,
        most: PARTS,
        nodes: 0,
        listed: vec![],
    };
    // As one that is in something, and so none that is hidden.
    let dialog = walk.node(dialog, 1)?;
    Some(dialog_text(&dialog, owner))
}
