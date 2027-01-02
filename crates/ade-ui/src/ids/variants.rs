use ade_core::VariantGroupId;
use gpui_kit::ElementId;

pub const VARIANTS_PAGE: &str = "variants-page";
pub const VARIANTS_SCROLL: &str = "variants-scroll";
pub const VARIANTS_NAMES: &str = "variants-names";
pub const VARIANTS_BACK: &str = "variants-back";
pub const VARIANTS_PAIR: &str = "variants-pair";
pub const VARIANTS_MORE: &str = "variants-more";
pub const VARIANTS_DIFF: &str = "variants-diff";
pub const VARIANTS_FROM_THE_DIFF: &str = "variants-from-the-diff";
pub const VARIANTS_CAME_TO: &str = "variants-came-to";
pub const VARIANTS_STRIP: &str = "variants-strip";
pub const VARIANTS_RETHINK: &str = "variants-rethink";
pub const VARIANTS_OF_THE_CHAT: &str = "variants-of-the-chat";
pub const TRY_SEVERAL: &str = "try-several";
pub const VARIANTS_ADD: &str = "variants-add";
pub const VARIANTS_TO_THE_QUEUE: &str = "variants-to-the-queue";
pub const VARIANTS_FORECAST: &str = "variants-forecast";
pub const VARIANTS_IN_THE_WAY: &str = "variants-in-the-way";
pub const VARIANTS_COMMIT_FIRST: &str = "variants-commit-first";
pub const VARIANTS_WITHOUT_THEM: &str = "variants-without-them";
pub const VARIANTS_FREE_SOME: &str = "variants-free-some";

fn of(what: &'static str, no: u8) -> ElementId {
    ElementId::Name(format!("{what}-{no}").into())
}

pub fn variant_head(no: u8) -> ElementId {
    of("variant-head", no)
}

pub fn variant_picture(no: u8) -> ElementId {
    of("variant-picture", no)
}

pub fn variant_picture_comes(no: u8) -> ElementId {
    of("variant-picture-comes", no)
}

pub fn variant_take(no: u8) -> ElementId {
    of("variant-take", no)
}

pub fn variant_chat(no: u8) -> ElementId {
    of("variant-chat", no)
}

pub fn variant_row_name(row: &'static str) -> ElementId {
    ElementId::Name(format!("variant-row-name-{row}").into())
}

pub fn variant_row(row: &'static str) -> ElementId {
    ElementId::Name(format!("variant-row-{row}").into())
}

pub fn variant_line(no: u8) -> ElementId {
    of("variant-line", no)
}

pub fn variant_line_opens(no: u8) -> ElementId {
    of("variant-line-opens", no)
}

pub fn variant_model(no: u8) -> ElementId {
    of("variant-model", no)
}

pub fn variant_effort(no: u8) -> ElementId {
    of("variant-effort", no)
}

pub fn variant_hint(no: u8) -> ElementId {
    of("variant-hint", no)
}

pub fn variant_out(no: u8) -> ElementId {
    of("variant-out", no)
}

pub fn variants_kept(group: VariantGroupId, no: u8) -> ElementId {
    ElementId::Name(format!("variants-kept-{group}-{no}").into())
}

pub fn variants_let_go(group: VariantGroupId, no: u8) -> ElementId {
    ElementId::Name(format!("variants-let-go-{group}-{no}").into())
}
