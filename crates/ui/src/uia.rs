//! Tells screen readers and other assistive technologies what is in a window, through UI Automation. The elements are
//! the ones of the last drawing, in reading order, as direct children of the window.
//!
//! The objects given to Windows only know the number of the window. Windows calls them on the thread of the interface,
//! where the window itself is found; anywhere else there is nothing to find.
#![allow(non_upper_case_globals)] // The names are the ones of Windows.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{ClientToScreen, ScreenToClient};
use windows::Win32::System::Com::SAFEARRAY;
use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
use windows::Win32::System::Variant::{VARIANT, VT_I4};
use windows::Win32::UI::Accessibility::*;
use windows::core::{BOOL, BSTR, Error, IUnknown, Interface, PCWSTR, Result, implement};

use crate::geom::{Rect, pt};
use crate::node::{Id, Role};
use crate::ui::Accessible;

/// What an assistive technology asks a window to do.
pub(crate) enum Act {
    Invoke,
    Focus,
    Reveal,
    Number(f32),
    Text(String),
}

/// The window behind the elements.
pub(crate) trait Source {
    fn hwnd(&self) -> HWND;
    fn scale(&self) -> f32;
    fn elements(&self) -> Vec<Id>;
    fn element(&self, id: Id) -> Option<Accessible>;
    fn focused(&self) -> Option<Id>;
    fn is_expanded(&self, id: Id) -> bool;
    fn act(&self, id: Id, a: Act);
}

thread_local! {
    static WINDOWS: RefCell<HashMap<isize, Weak<dyn Source>>> = RefCell::new(HashMap::new());
}

fn know(source: &Rc<dyn Source>) -> isize {
    let h = source.hwnd().0 as isize;
    WINDOWS.with_borrow_mut(|w| w.insert(h, Rc::downgrade(source)));
    h
}

fn window(hwnd: isize) -> Result<Rc<dyn Source>> {
    let found = WINDOWS.with_borrow(|w| w.get(&hwnd).and_then(Weak::upgrade));
    found.filter(|s| !s.hwnd().is_invalid()).ok_or_else(gone)
}

fn gone() -> Error {
    Error::from_hresult(windows::core::HRESULT(UIA_E_ELEMENTNOTAVAILABLE as i32))
}

fn nothing() -> Error {
    // The caller reads it as "there is none", which is not a failure.
    Error::empty()
}

/// Answer to `WM_GETOBJECT`.
pub(crate) fn answer(source: Rc<dyn Source>, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if lp.0 as i32 != UiaRootObjectId {
        return None;
    }
    let root: IRawElementProviderSimple = Root(know(&source)).into();
    Some(unsafe { UiaReturnRawElementProvider(source.hwnd(), wp, lp, &root) })
}

/// The window is closing: nobody can ask about it any more.
pub(crate) fn goodbye(hwnd: HWND) {
    if WINDOWS.with_borrow_mut(|w| w.remove(&(hwnd.0 as isize))).is_none() {
        return;
    }
    unsafe {
        UiaReturnRawElementProvider(hwnd, WPARAM(0), LPARAM(0), None);
    }
}

pub(crate) fn somebody_listens() -> bool {
    unsafe { UiaClientsAreListening() }.as_bool()
}

pub(crate) fn focus_moved(source: &Rc<dyn Source>, id: Id) {
    let part: IRawElementProviderSimple = Part { hwnd: know(source), id }.into();
    unsafe {
        let _ = UiaRaiseAutomationEvent(&part, UIA_AutomationFocusChangedEventId);
    }
}

/// A message came up, far from the focus.
pub(crate) fn message_came(source: &Rc<dyn Source>, id: Id) {
    let part: IRawElementProviderSimple = Part { hwnd: know(source), id }.into();
    unsafe {
        let _ = UiaRaiseAutomationEvent(&part, UIA_LiveRegionChangedEventId);
    }
}

/// Other elements are on the screen: a page opened, a list changed.
pub(crate) fn elements_changed(source: &Rc<dyn Source>) {
    let root: IRawElementProviderSimple = Root(know(source)).into();
    unsafe {
        let _ = UiaRaiseStructureChangedEvent(&root, StructureChangeType_ChildrenInvalidated, std::ptr::null_mut(), 0);
    }
}

const OPTIONS: ProviderOptions =
    ProviderOptions(ProviderOptions_ServerSideProvider.0 | ProviderOptions_UseComThreading.0);

#[implement(IRawElementProviderSimple, IRawElementProviderFragment, IRawElementProviderFragmentRoot, Agile = false)]
struct Root(isize);

impl Root_Impl {
    fn part(&self, id: Id) -> IRawElementProviderFragment {
        Part { hwnd: self.0, id }.into()
    }

    fn window(&self) -> Result<Rc<dyn Source>> {
        window(self.0)
    }
}

impl IRawElementProviderSimple_Impl for Root_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(OPTIONS)
    }

    fn GetPatternProvider(&self, _: UIA_PATTERN_ID) -> Result<IUnknown> {
        Err(nothing())
    }

    fn GetPropertyValue(&self, _: UIA_PROPERTY_ID) -> Result<VARIANT> {
        // The name and everything else come from the window itself.
        Ok(VARIANT::default())
    }

    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        unsafe { UiaHostProviderFromHwnd(self.window()?.hwnd()) }
    }
}

impl IRawElementProviderFragment_Impl for Root_Impl {
    fn Navigate(&self, to: NavigateDirection) -> Result<IRawElementProviderFragment> {
        let list = self.window()?.elements();
        let id = match to {
            NavigateDirection_FirstChild => list.first(),
            NavigateDirection_LastChild => list.last(),
            _ => None,
        };
        id.map(|id| self.part(*id)).ok_or_else(nothing)
    }

    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }

    fn BoundingRectangle(&self) -> Result<UiaRect> {
        // Windows knows where its window is.
        Ok(UiaRect::default())
    }

    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }

    fn SetFocus(&self) -> Result<()> {
        Ok(())
    }

    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(Root(self.0).into())
    }
}

impl IRawElementProviderFragmentRoot_Impl for Root_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> Result<IRawElementProviderFragment> {
        let w = self.window()?;
        let mut p = POINT { x: x as i32, y: y as i32 };
        unsafe {
            let _ = ScreenToClient(w.hwnd(), &mut p);
        }
        let p = pt(p.x as f32 / w.scale(), p.y as f32 / w.scale());
        let found = w.elements().into_iter().rev().find(|id| w.element(*id).is_some_and(|e| e.rect.contains(p)));
        found.map(|id| self.part(id)).ok_or_else(nothing)
    }

    fn GetFocus(&self) -> Result<IRawElementProviderFragment> {
        self.window()?.focused().map(|id| self.part(id)).ok_or_else(nothing)
    }
}

#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IInvokeProvider,
    IToggleProvider,
    ISelectionItemProvider,
    IRangeValueProvider,
    IValueProvider,
    IExpandCollapseProvider,
    IScrollItemProvider,
    Agile = false
)]
struct Part {
    hwnd: isize,
    id: Id,
}

impl Part_Impl {
    fn window(&self) -> Result<Rc<dyn Source>> {
        window(self.hwnd)
    }

    fn get(&self) -> Result<Accessible> {
        self.window()?.element(self.id).ok_or_else(gone)
    }

    fn act(&self, a: Act) -> Result<()> {
        if self.get()?.disabled {
            return Err(Error::from_hresult(windows::core::HRESULT(UIA_E_ELEMENTNOTENABLED as i32)));
        }
        self.window()?.act(self.id, a);
        Ok(())
    }

    fn shown(&self, r: Rect) -> bool {
        self.window().is_ok_and(|w| {
            let mut c = RECT::default();
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(w.hwnd(), &mut c);
            }
            let k = w.scale();
            !r.is_empty()
                && r.right() > 0.0
                && r.bottom() > 0.0
                && r.x * k < c.right as f32
                && r.y * k < c.bottom as f32
        })
    }
}

fn control_type(r: Role) -> UIA_CONTROLTYPE_ID {
    match r {
        Role::Button => UIA_ButtonControlTypeId,
        Role::Toggle => UIA_CheckBoxControlTypeId,
        Role::Radio => UIA_RadioButtonControlTypeId,
        Role::Slider => UIA_SliderControlTypeId,
        Role::Field => UIA_EditControlTypeId,
        Role::Select => UIA_ComboBoxControlTypeId,
        Role::Tab => UIA_TabItemControlTypeId,
        Role::Image => UIA_ImageControlTypeId,
        Role::Heading | Role::Label | Role::Message => UIA_TextControlTypeId,
        Role::Dialog | Role::None => UIA_GroupControlTypeId,
    }
}

impl IRawElementProviderSimple_Impl for Part_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(OPTIONS)
    }

    fn GetPatternProvider(&self, id: UIA_PATTERN_ID) -> Result<IUnknown> {
        let e = self.get()?;
        let has = match id {
            UIA_InvokePatternId => e.role == Role::Button,
            UIA_TogglePatternId => e.role == Role::Toggle,
            UIA_SelectionItemPatternId => matches!(e.role, Role::Radio | Role::Tab),
            UIA_RangeValuePatternId => e.range.is_some(),
            UIA_ValuePatternId => e.value.is_some(),
            UIA_ExpandCollapsePatternId => e.role == Role::Select,
            UIA_ScrollItemPatternId => e.focusable,
            _ => false,
        };
        if !has {
            return Err(nothing());
        }
        let me: IRawElementProviderSimple = Part { hwnd: self.hwnd, id: self.id }.into();
        me.cast()
    }

    fn GetPropertyValue(&self, id: UIA_PROPERTY_ID) -> Result<VARIANT> {
        let e = self.get()?;
        let text = |s: &str| VARIANT::from(BSTR::from(s));
        Ok(match id {
            UIA_ControlTypePropertyId => control_type(e.role).0.into(),
            UIA_NamePropertyId => text(&e.label),
            UIA_AutomationIdPropertyId => text(&format!("{:x}", self.id)),
            UIA_IsEnabledPropertyId => (!e.disabled).into(),
            UIA_IsKeyboardFocusablePropertyId => (e.focusable && !e.disabled).into(),
            UIA_HasKeyboardFocusPropertyId => (self.window()?.focused() == Some(self.id)).into(),
            UIA_IsOffscreenPropertyId => (!self.shown(e.rect)).into(),
            UIA_IsControlElementPropertyId | UIA_IsContentElementPropertyId => true.into(),
            UIA_IsDialogPropertyId if e.role == Role::Dialog => true.into(),
            UIA_HeadingLevelPropertyId if e.role == Role::Heading => HeadingLevel2.0.into(),
            UIA_LiveSettingPropertyId if e.role == Role::Message => Polite.0.into(),
            UIA_FrameworkIdPropertyId => text("Atlas"),
            _ => VARIANT::default(),
        })
    }

    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        Err(nothing())
    }
}

impl IRawElementProviderFragment_Impl for Part_Impl {
    fn Navigate(&self, to: NavigateDirection) -> Result<IRawElementProviderFragment> {
        let w = self.window()?;
        if to == NavigateDirection_Parent {
            return Ok(Root(self.hwnd).into());
        }
        let list = w.elements();
        let i = list.iter().position(|x| *x == self.id).ok_or_else(gone)?;
        let id = match to {
            NavigateDirection_NextSibling => list.get(i + 1),
            NavigateDirection_PreviousSibling => i.checked_sub(1).and_then(|i| list.get(i)),
            _ => None,
        };
        id.map(|id| Part { hwnd: self.hwnd, id: *id }.into()).ok_or_else(nothing)
    }

    fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
        let parts = [UiaAppendRuntimeId as i32, self.id as i32, (self.id >> 32) as i32];
        unsafe {
            let a = SafeArrayCreateVector(VT_I4, 0, parts.len() as u32);
            if a.is_null() {
                return Err(Error::from_hresult(E_OUTOFMEMORY));
            }
            for (i, v) in parts.iter().enumerate() {
                SafeArrayPutElement(a, &(i as i32), v as *const i32 as _)?;
            }
            Ok(a)
        }
    }

    fn BoundingRectangle(&self) -> Result<UiaRect> {
        let w = self.window()?;
        let r = self.get()?.rect;
        let k = w.scale();
        let mut p = POINT::default();
        unsafe {
            let _ = ClientToScreen(w.hwnd(), &mut p);
        }
        let f = |v: f32| (v * k) as f64;
        Ok(UiaRect { left: p.x as f64 + f(r.x), top: p.y as f64 + f(r.y), width: f(r.w), height: f(r.h) })
    }

    fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
        Ok(std::ptr::null_mut())
    }

    fn SetFocus(&self) -> Result<()> {
        self.act(Act::Focus)
    }

    fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
        Ok(Root(self.hwnd).into())
    }
}

impl IInvokeProvider_Impl for Part_Impl {
    fn Invoke(&self) -> Result<()> {
        self.act(Act::Invoke)
    }
}

impl IToggleProvider_Impl for Part_Impl {
    fn Toggle(&self) -> Result<()> {
        self.act(Act::Invoke)
    }

    fn ToggleState(&self) -> Result<ToggleState> {
        Ok(if self.get()?.checked == Some(true) { ToggleState_On } else { ToggleState_Off })
    }
}

impl ISelectionItemProvider_Impl for Part_Impl {
    fn Select(&self) -> Result<()> {
        self.act(Act::Invoke)
    }

    fn AddToSelection(&self) -> Result<()> {
        self.act(Act::Invoke)
    }

    fn RemoveFromSelection(&self) -> Result<()> {
        Err(Error::from_hresult(windows::core::HRESULT(UIA_E_INVALIDOPERATION as i32)))
    }

    fn IsSelected(&self) -> Result<BOOL> {
        Ok((self.get()?.checked == Some(true)).into())
    }

    fn SelectionContainer(&self) -> Result<IRawElementProviderSimple> {
        Err(nothing())
    }
}

impl IRangeValueProvider_Impl for Part_Impl {
    fn SetValue(&self, v: f64) -> Result<()> {
        self.act(Act::Number(v as f32))
    }

    fn Value(&self) -> Result<f64> {
        Ok(self.get()?.range.map_or(0.0, |r| r.0) as f64)
    }

    fn IsReadOnly(&self) -> Result<BOOL> {
        Ok(self.get()?.disabled.into())
    }

    fn Maximum(&self) -> Result<f64> {
        Ok(self.get()?.range.map_or(0.0, |r| r.2) as f64)
    }

    fn Minimum(&self) -> Result<f64> {
        Ok(self.get()?.range.map_or(0.0, |r| r.1) as f64)
    }

    fn LargeChange(&self) -> Result<f64> {
        Ok(self.get()?.range.map_or(0.0, |r| (r.2 - r.1) / 10.0) as f64)
    }

    fn SmallChange(&self) -> Result<f64> {
        Ok(self.get()?.range.map_or(0.0, |r| (r.2 - r.1) / 100.0) as f64)
    }
}

impl IValueProvider_Impl for Part_Impl {
    fn SetValue(&self, v: &PCWSTR) -> Result<()> {
        let s = unsafe { v.to_string() }.map_err(|_| Error::from_hresult(E_INVALIDARG))?;
        self.act(Act::Text(s))
    }

    fn Value(&self) -> Result<BSTR> {
        Ok(BSTR::from(self.get()?.value.unwrap_or_default()))
    }

    fn IsReadOnly(&self) -> Result<BOOL> {
        let e = self.get()?;
        Ok((e.disabled || e.role != Role::Field).into())
    }
}

impl IExpandCollapseProvider_Impl for Part_Impl {
    fn Expand(&self) -> Result<()> {
        if self.window()?.is_expanded(self.id) { Ok(()) } else { self.act(Act::Invoke) }
    }

    fn Collapse(&self) -> Result<()> {
        if self.window()?.is_expanded(self.id) { self.act(Act::Invoke) } else { Ok(()) }
    }

    fn ExpandCollapseState(&self) -> Result<ExpandCollapseState> {
        let open = self.window()?.is_expanded(self.id);
        Ok(if open { ExpandCollapseState_Expanded } else { ExpandCollapseState_Collapsed })
    }
}

impl IScrollItemProvider_Impl for Part_Impl {
    fn ScrollIntoView(&self) -> Result<()> {
        self.act(Act::Reveal)
    }
}
