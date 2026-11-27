//! [`SelectMaskBar`]: Select and Mask's options bar.

use egui::{Response, Ui};

use std::sync::Arc;

use craft_behavior::{EditEvent, EditEvents, IconId, Mixed};
use craft_ui::bars::{Bar, BarKind};
use craft_ui::buttons::{Button, IconButton};
use craft_ui::choice::Checkbox;
use craft_ui::contract::{Bind, NoValue, Outcome, Pattern, Props as _, Show as _, ShowContainer as _, TooltipSpec, clicked};
use craft_ui::form::Field;
use craft_ui::runtime::env::{Env, UnitKind};
use craft_ui::text::NumberField;

use super::tools::{BrushSizes, SelectMaskTool, SelectMaskToolOptions};
use super::words::SelectMaskWords;

/// The most a Brush hardness field takes.
const HARDNESS_MAX: f64 = 100.0;

// fork: photocraft-fork, "Refine Hair in Select and Mask"
/// What the app tells the bar to turn Refine Hair on: the Protect Subject box and whether a run waits. Without it the bar
/// shows Refine Hair disabled, as the framework does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RefineHairControl {
    /// The Protect Subject box is ticked.
    pub protect: bool,
    /// The box can be used (the app's segmentation model is there); otherwise it is greyed out with the reason.
    pub protect_enabled: bool,
    /// A Refine Hair run waits on the app (its model is preparing): the button stops it.
    pub waiting: bool,
}

impl RefineHairControl {
    /// A control with the box `protect`, usable or not, and no run waiting.
    pub fn new(protect: bool, protect_enabled: bool) -> Self {
        Self { protect, protect_enabled, waiting: false }
    }

    /// Whether a run waits.
    #[must_use]
    pub fn waiting(mut self, waiting: bool) -> Self {
        self.waiting = waiting;
        self
    }
}

/// What [`SelectMaskBar::show`] reports.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SelectMaskBarOutput {
    /// The bar's response.
    pub response: Response,
    /// The edit lifecycle of the options the user changed this pass, in order, with the options after it
    /// (already written to the options passed in).
    pub edit: EditEvents<SelectMaskToolOptions>,
    /// Sample All Layers changed: the preview is asked for again.
    pub sample_all_layers: bool,
    /// Select Subject pressed: the workspace records `SelectMaskEdit::Subject`.
    pub select_subject: bool,
    // fork: photocraft-fork, "Refine Hair in Select and Mask"
    /// Refine Hair pressed (only with [`SelectMaskBar::hair`]).
    pub refine_hair: bool,
    /// Stop pressed while a run waits.
    pub stop_refine_hair: bool,
    /// The Protect Subject box was clicked: its new state.
    pub protect_subject: Option<bool>,
}

impl Outcome for SelectMaskBarOutput {
    type Value = NoValue;

    fn response(&self) -> &Response {
        &self.response
    }
}

/// The options bar, full width under the title (`Bar`): for the editing tools + and − (Add, Subtract); for the brush
/// tools Size (1..=5000 px, a `NumberField`); for the Brush Hardness (0..=100 %); for Quick Selection, Refine Edge
/// Brush and Object Selection Sample All Layers; for the editing tools Select Subject and Refine Hair, disabled with
/// the reason "Refine Hair needs hair detection, which isn't available yet" (lead call 28). The current tool's icon
/// is the strip's, which marks it.
#[derive(Pattern)]
pub struct SelectMaskBar<'a> {
    tool: SelectMaskTool,
    options: &'a mut SelectMaskToolOptions,
    hair: Option<RefineHairControl>,
}

impl<'a> SelectMaskBar<'a> {
    /// The bar for `tool`, editing `options` in place.
    pub fn new(tool: SelectMaskTool, options: &'a mut SelectMaskToolOptions) -> Self {
        Self { tool, options, hair: None }
    }

    // fork: photocraft-fork, "Refine Hair in Select and Mask"
    /// Turns Refine Hair on: the button and the Protect Subject box report through the output.
    #[must_use]
    pub fn hair(mut self, hair: RefineHairControl) -> Self {
        self.hair = Some(hair);
        self
    }

    /// Draws the bar and returns its response and the edits it made.
    pub fn show(self, ui: &mut Ui) -> SelectMaskBarOutput {
        // pc: crates/ui-egui/src/dialogs/select_mask_ui.rs:1497 `options_bar`.
        let Self { tool, options, hair } = self;
        let words = Env::of(ui).words::<SelectMaskWords>();
        let mut edit = EditEvents::new();
        let mut sample_all_layers = false;
        let mut select_subject = false;
        let (mut refine_hair, mut stop_refine_hair, mut protect_subject) = (false, false, None);
        let shown = Bar::new(words.name.clone(), BarKind::Options).show(ui, |ui, _| {
            edit = EditEvents::new();
            if tool.edits() {
                for (add, icon, name, salt) in [(true, "plus", &words.add, "add"), (false, "minus", &words.subtract, "subtract")] {
                    let button = IconButton::new(IconId::new(icon)).label(name.clone()).id_salt(salt).selected(options.add == add).show(ui);
                    if clicked(&button) && options.add != add {
                        let before = *options;
                        options.add = add;
                        let label: Arc<str> = Arc::from(name.as_str());
                        edit.push(EditEvent::set(Mixed::Same(before), *options, label, None));
                    }
                }
            }
            if tool.brushes() {
                let size = options.sizes.get(tool);
                let field = Field::new(words.size.clone()).show(ui, |ui, _| {
                    NumberField::new(words.size.clone(), Bind::given(Some(size))).range(BrushSizes::RANGE).unit_kind(UnitKind::Pixels).show(ui)
                });
                for event in field.inner.into_iter().flat_map(|number| number.edit.events) {
                    if let Some(Some(value)) = event.value()
                        && *value != size
                    {
                        options.sizes.set(tool, *value);
                    }
                    edit.push(event.map(|_| *options));
                }
            }
            if tool == SelectMaskTool::Brush {
                let field = Field::new(words.hardness.clone()).show(ui, |ui, _| {
                    NumberField::new(words.hardness.clone(), Bind::given(Some(options.hardness)))
                        .range(0.0..=HARDNESS_MAX)
                        .unit_kind(UnitKind::Percent)
                        .show(ui)
                });
                for event in field.inner.into_iter().flat_map(|number| number.edit.events) {
                    if let Some(Some(value)) = event.value() {
                        options.hardness = value.clamp(0.0, HARDNESS_MAX);
                    }
                    edit.push(event.map(|_| *options));
                }
            }
            if matches!(tool, SelectMaskTool::Quick | SelectMaskTool::RefineEdge | SelectMaskTool::Object) {
                let check = Checkbox::new(Bind::given(options.sample_all_layers)).label(words.sample_all_layers.clone()).show(ui);
                for event in check.events {
                    if let Some(&on) = event.value() {
                        options.sample_all_layers = on;
                    }
                    sample_all_layers = true;
                    edit.push(event.map(|_| *options));
                }
            }
            if tool.edits() {
                select_subject = clicked(&Button::new(words.select_subject.clone()).id_salt("select-subject").show(ui));
                match hair {
                    // Hair detection is not available: the button says so.
                    None => {
                        Button::new(words.refine_hair.clone())
                            .id_salt("refine-hair")
                            .enabled(false)
                            .tooltip(TooltipSpec::new(words.refine_hair.clone()).disabled_text(words.refine_hair_missing.clone()))
                            .show(ui);
                    }
                    Some(hair) => {
                        let label = if hair.waiting { &words.stop_refine_hair } else { &words.refine_hair };
                        let pressed = clicked(&Button::new(label.clone()).id_salt("refine-hair").show(ui));
                        (refine_hair, stop_refine_hair) = (pressed && !hair.waiting, pressed && hair.waiting);
                        let shown = hair.protect && hair.protect_enabled;
                        let check = Checkbox::new(Bind::given(shown))
                            .label(words.protect_subject.clone())
                            .id_salt("protect-subject")
                            .enabled(hair.protect_enabled)
                            .tooltip(TooltipSpec::new(words.protect_subject.clone()).disabled_text(words.protect_subject_missing.clone()))
                            .show(ui);
                        if let Some(&on) = check.events.value()
                            && on != shown
                        {
                            protect_subject = Some(on);
                        }
                    }
                }
            }
        });
        SelectMaskBarOutput {
            response: shown.output.response,
            edit,
            sample_all_layers,
            select_subject,
            refine_hair,
            stop_refine_hair,
            protect_subject,
        }
    }
}
