//! UI Automation on the bound target only: ElementFromHandleBuildCache on each
//! of the target's top-level windows with one cache request (control view,
//! subtree), then `uia::to_ax`. Field values are read afterwards for plain
//! text fields only; a password field, and anything under one, is never read.
//!
//! A Store app is read from its CoreWindow (winlist::owner), never from the
//! frame host that draws every Store app.
//!
//! Acting never touches the pointer: InvokePattern, TogglePattern,
//! SelectionItemPattern, ExpandCollapsePattern, ValuePattern.SetValue and
//! SetFocus on the element the session picked from the table, and as the last
//! press choice LegacyIAccessible DoDefaultAction (classic Win32 controls with
//! none of those patterns). One action is chosen in `uia::plan_act`; never a
//! password field.
//!
//! For the whole screen, one element of whatever app is told alone ([`alone`]).

mod alone;

use dardo_console::backend::{Accessibility, Deed};
use dardo_console::plan::Mapping;
use dardo_console::privacy::{AxNode, TargetBinding};
use dardo_protocol::brain::AxElement;
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationCacheRequest, IUIAutomationElement, IUIAutomationElementArray,
    IUIAutomationExpandCollapsePattern, IUIAutomationInvokePattern, IUIAutomationLegacyIAccessiblePattern,
    IUIAutomationSelectionItemPattern, IUIAutomationTogglePattern, IUIAutomationValuePattern, TreeScope,
    TreeScope_Subtree, UIA_AutomationIdPropertyId, UIA_BoundingRectanglePropertyId, UIA_ClassNamePropertyId,
    UIA_ControlTypePropertyId, UIA_ExpandCollapsePatternId, UIA_HelpTextPropertyId, UIA_InvokePatternId,
    UIA_IsDialogPropertyId, UIA_IsEnabledPropertyId, UIA_IsInvokePatternAvailablePropertyId, UIA_IsPasswordPropertyId,
    UIA_IsSelectionItemPatternAvailablePropertyId, UIA_IsTogglePatternAvailablePropertyId,
    UIA_IsValuePatternAvailablePropertyId, UIA_LegacyIAccessiblePatternId, UIA_NamePropertyId, UIA_PROPERTY_ID,
    UIA_ProcessIdPropertyId, UIA_SelectionItemPatternId, UIA_TogglePatternId, UIA_ValueIsReadOnlyPropertyId,
    UIA_ValuePatternId, UIA_WindowIsModalPropertyId,
};
use windows::core::BSTR;

use self::alone::Question;
use super::probe;
use crate::uia::{self, Patterns, UiaAct, UiaElement, property};
use crate::winlist;

// The pure module's ids are the SDK's: checked when this compiles for Windows.
const _: () = {
    assert!(UIA_BoundingRectanglePropertyId.0 == property::BOUNDING_RECTANGLE);
    assert!(UIA_ProcessIdPropertyId.0 == property::PROCESS_ID);
    assert!(UIA_ControlTypePropertyId.0 == property::CONTROL_TYPE);
    assert!(UIA_NamePropertyId.0 == property::NAME);
    assert!(UIA_IsEnabledPropertyId.0 == property::IS_ENABLED);
    assert!(UIA_AutomationIdPropertyId.0 == property::AUTOMATION_ID);
    assert!(UIA_HelpTextPropertyId.0 == property::HELP_TEXT);
    assert!(UIA_IsPasswordPropertyId.0 == property::IS_PASSWORD);
    assert!(UIA_ClassNamePropertyId.0 == property::CLASS_NAME);
    assert!(UIA_IsInvokePatternAvailablePropertyId.0 == property::HAS_INVOKE);
    assert!(UIA_IsSelectionItemPatternAvailablePropertyId.0 == property::HAS_SELECTION_ITEM);
    assert!(UIA_IsTogglePatternAvailablePropertyId.0 == property::HAS_TOGGLE);
    assert!(UIA_IsValuePatternAvailablePropertyId.0 == property::HAS_VALUE);
    assert!(UIA_ValueIsReadOnlyPropertyId.0 == property::VALUE_IS_READ_ONLY);
    assert!(UIA_WindowIsModalPropertyId.0 == property::WINDOW_IS_MODAL);
    assert!(UIA_IsDialogPropertyId.0 == property::IS_DIALOG);
};

/// Bounds of one read, so a huge app cannot stall the session.
const MAX_NODES: usize = 3000;
const MAX_DEPTH: usize = 40;

fn err(what: &'static str) -> impl Fn(windows::core::Error) -> String {
    move |e| format!("uia: {what}: {e}")
}

/// A cached property that is yes or no. `None`: it is neither, or not cached.
fn flag(e: &IUIAutomationElement, id: i32) -> Option<bool> {
    // SAFETY: a cached read on an element from this thread's UIA client.
    let value = unsafe { e.GetCachedPropertyValue(UIA_PROPERTY_ID(id)) }.ok()?;
    bool::try_from(&value).ok()
}

/// What is read of an element, and of which ones around it, in one call.
fn request(uia: &IUIAutomation, scope: TreeScope, ids: &[i32]) -> Result<IUIAutomationCacheRequest, String> {
    // SAFETY: settings of an object that was just made.
    unsafe {
        let cache = uia.CreateCacheRequest().map_err(err("cache request"))?;
        for id in ids {
            cache.AddProperty(UIA_PROPERTY_ID(*id)).map_err(err("cache property"))?;
        }
        for id in property::DIALOG {
            // An older system refuses IsDialog: the others still tell a dialog.
            let _ = cache.AddProperty(UIA_PROPERTY_ID(id));
        }
        cache.SetTreeScope(scope).map_err(err("tree scope"))?;
        cache
            .SetTreeFilter(&uia.ControlViewCondition().map_err(err("control view"))?)
            .map_err(err("tree filter"))?;
        Ok(cache)
    }
}

/// What its cache holds of an element, with its place on the screens.
fn known(e: &IUIAutomationElement) -> UiaElement {
    // SAFETY: cached reads on an element from this thread's UIA client.
    unsafe {
        let r = e.CachedBoundingRectangle().unwrap_or_default();
        UiaElement {
            control_type: e.CachedControlType().map(|c| c.0).unwrap_or(0), // unknown: "group", never listed as a control
            name: e.CachedName().map(|s| s.to_string()).unwrap_or_default(),
            automation_id: e.CachedAutomationId().map(|s| s.to_string()).unwrap_or_default(),
            help_text: e.CachedHelpText().map(|s| s.to_string()).unwrap_or_default(),
            is_enabled: e.CachedIsEnabled().map(|b| b.as_bool()).unwrap_or(false),
            is_password: e.CachedIsPassword().map(|b| b.as_bool()).unwrap_or(true), // unknown: treat as secret
            process_id: e.CachedProcessId().unwrap_or(0) as u32,
            class_name: e.CachedClassName().map(|s| s.to_string()).unwrap_or_default(),
            is_dialog: flag(e, property::IS_DIALOG).unwrap_or(false),
            is_modal: flag(e, property::WINDOW_IS_MODAL).unwrap_or(false),
            rect: [
                r.left as i64,
                r.top as i64,
                (r.right - r.left) as i64,
                (r.bottom - r.top) as i64,
            ],
            ..UiaElement::default()
        }
    }
}

/// What its cache holds of what is right in it.
fn parts(e: &IUIAutomationElement) -> impl Iterator<Item = IUIAutomationElement> {
    // SAFETY: a cached read on an element from this thread's UIA client.
    let children = unsafe { e.GetCachedChildren() }.ok();
    // SAFETY: the same, of a list that was read just now.
    let length = |all: &IUIAutomationElementArray| unsafe { all.Length() }.unwrap_or(0);
    let numbers = 0..children.as_ref().map_or(0, length);
    // SAFETY: a number below its length.
    numbers.filter_map(move |n| unsafe { children.as_ref()?.GetElement(n) }.ok())
}

pub struct WinAx {
    uia: IUIAutomation,
    cache: IUIAutomationCacheRequest,
    /// Live elements of the last read, indexed by `UiaElement::handle`.
    store: Vec<IUIAutomationElement>,
    last: Vec<UiaElement>,
}

impl WinAx {
    pub fn new() -> Result<WinAx, String> {
        // SAFETY: COM is initialized (MTA) by win::init.
        let uia: IUIAutomation =
            unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.map_err(err("CUIAutomation"))?;
        let ids = [&property::KIND[..], &property::NAMES].concat();
        Ok(WinAx {
            cache: request(&uia, TreeScope_Subtree, &ids)?,
            uia,
            store: Vec::new(),
            last: Vec::new(),
        })
    }

    /// One cached element to the pure struct; its value read only when allowed.
    fn read(&mut self, e: &IUIAutomationElement, under_password: bool, depth: usize) -> UiaElement {
        let mut out = UiaElement {
            handle: self.store.len(),
            ..known(e)
        };
        self.store.push(e.clone());
        if uia::reads_value(out.control_type, out.is_password, under_password) {
            // SAFETY: a call on an element from this thread's UIA client.
            let value = unsafe {
                e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .and_then(|pattern| pattern.CurrentValue())
            };
            out.value = value.ok().map(|value| uia::clip_value(&value.to_string()));
        }
        if depth < MAX_DEPTH {
            for part in parts(e) {
                if self.store.len() >= MAX_NODES {
                    break;
                }
                let part = self.read(&part, under_password || out.is_password, depth + 1);
                out.children.push(part);
            }
        }
        out
    }

    fn patterns(e: &IUIAutomationElement) -> Patterns {
        // SAFETY: pattern queries on a live element; failures mean "not supported".
        unsafe {
            Patterns {
                invoke: e
                    .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                    .is_ok(),
                toggle: e
                    .GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                    .is_ok(),
                selection_item: e
                    .GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId)
                    .is_ok(),
                expand_collapse: e
                    .GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId)
                    .is_ok(),
                value: e
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .is_ok(),
                default_action: e
                    .GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(UIA_LegacyIAccessiblePatternId)
                    .and_then(|p| p.CurrentDefaultAction())
                    .is_ok_and(|a| !a.is_empty()),
            }
        }
    }
}

/// From the pixels of the screen to those of the picture. The program is
/// aware of the DPI of each display, so that a point is a pixel.
fn map_rects(e: &mut UiaElement, picture: &Mapping) {
    e.rect = picture.to_picture(e.rect.map(|side| side as f64));
    for c in &mut e.children {
        map_rects(c, picture);
    }
}

impl Accessibility for WinAx {
    fn tree(&mut self, target: TargetBinding, picture: &Mapping) -> Result<Vec<AxNode>, String> {
        self.store.clear();
        self.last.clear();
        if probe::start_time(target.pid) != Some(target.start_time) {
            return Err("uia: the target app exited".into());
        }
        // Only the target's own top-level windows: no other process is read.
        // File Explorer's desktop and taskbars are left out (winlist::ax_windows).
        let windows = probe::windows();
        let classes: Vec<(isize, String)> = winlist::paint_order(&windows, target)
            .into_iter()
            .rev()
            .map(|(hwnd, _)| (hwnd, probe::class_name(probe::hwnd(hwnd))))
            .collect();
        let classes: Vec<(isize, &str)> = classes.iter().map(|(h, c)| (*h, c.as_str())).collect();
        for hwnd in winlist::ax_windows(&classes) {
            // A Store app is read from its CoreWindow: the frame around it
            // belongs to the frame host, and to_ax drops other processes' nodes.
            let (pid, root) = probe::owner_of(probe::hwnd(hwnd));
            if pid != target.pid {
                continue; // changed owner between the list and the read
            }
            // SAFETY: a window of the target, checked just above.
            let root = match unsafe { self.uia.ElementFromHandleBuildCache(probe::hwnd(root), &self.cache) } {
                Ok(r) => r,
                Err(_) => continue, // closed between the list and the read
            };
            let mut e = self.read(&root, false, 0);
            map_rects(&mut e, picture);
            self.last.push(e);
        }
        let start = probe::memo_start_time();
        Ok(self.last.iter().map(|e| uia::to_ax(e, &start)).collect())
    }

    fn at(&mut self, [x, y]: [f64; 2], picture: &Mapping) -> Result<Option<AxNode>, String> {
        // The pixel that a click there goes to.
        let (x, y) = picture.to_global((x.floor() as i64, y.floor() as i64));
        let there = POINT {
            x: x.floor() as i32,
            y: y.floor() as i32,
        };
        Ok(alone::answer(Question::At(there), *picture))
    }

    fn focus(&mut self, picture: &Mapping) -> Result<Option<AxNode>, String> {
        Ok(alone::answer(Question::Focus, *picture))
    }

    fn act(&mut self, target: TargetBinding, element: &AxElement, deed: &Deed) -> Result<(), String> {
        let start = probe::memo_start_time();
        let found = uia::locate(&self.last, element, &start, target)
            .ok_or("stale_target")?
            .clone();
        let live = self.store.get(found.handle).ok_or("stale_target")?.clone();
        let mut e = found;
        e.patterns = Self::patterns(&live);
        // The current text, to append to (never read for a password field:
        // plan_act refuses those before anything is read or written).
        let current = if matches!(deed, Deed::Type(_)) && !e.is_password {
            // SAFETY: ValuePattern on a live, non-password element of the target.
            unsafe {
                let p = live
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .ok();
                if let Some(p) = &p
                    && p.CurrentIsReadOnly().map(|b| b.as_bool()).unwrap_or(true)
                {
                    return Err("bad_command: the field is read-only".into());
                }
                p.and_then(|p| p.CurrentValue().ok()).map(|v| v.to_string())
            }
        } else {
            None
        };
        let act = uia::plan_act(&e, deed, current.as_deref())?;
        // SAFETY: pattern calls on a live element of the bound target.
        unsafe {
            match &act {
                UiaAct::Invoke => live
                    .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                    .and_then(|p| p.Invoke()),
                UiaAct::Toggle => live
                    .GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId)
                    .and_then(|p| p.Toggle()),
                UiaAct::Select => live
                    .GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId)
                    .and_then(|p| p.Select()),
                UiaAct::Expand => live
                    .GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId)
                    .and_then(|p| p.Expand()),
                UiaAct::DefaultAction => live
                    .GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(UIA_LegacyIAccessiblePatternId)
                    .and_then(|p| p.DoDefaultAction()),
                UiaAct::Focus => live.SetFocus(),
                UiaAct::SetValue(v) => live
                    .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .and_then(|p| p.SetValue(&BSTR::from(v.as_str()))),
            }
        }
        .map_err(err("act"))
    }
}
