#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static BEFORE_THE_FIRST_TEST: extern "C" fn() = allow_many_files;

extern "C" fn allow_many_files() {
    ade_core::allow_many_files().ok();
}
