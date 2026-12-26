use ade_files::Choice;
use gpui_kit::{Context, Window};

use super::CodePage;
use crate::editor::reasons::Act;
use crate::editor::settle::Pick;

impl CodePage {
    pub(in crate::editor) fn acts(
        &mut self,
        act: Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match act {
            Act::SweepBack => return self.sweeps_back(window, cx),
            Act::ForgetTheSweep => return self.forgets_the_sweep(cx),
            _ => {}
        }
        let Some(front) = self.front().cloned() else {
            return;
        };
        let path = front.read(cx).path().to_owned();
        match act {
            Act::TryAgain | Act::Save | Act::CreateAgain => self.save(window, cx),
            Act::Discard => front.update(cx, |document, cx| document.discard(window, cx)),
            Act::ShowInFinder => cx.reveal_path(&path),
            Act::OpenIn if front.read(cx).shut().is_some() => cx.open_with_system(&path),
            Act::OpenIn => self.opens_the_front_outside(window, cx),
            Act::Close => self.close(&path, window, cx),
            Act::ShowJoined => front.update(cx, |document, cx| document.shows_what_was_joined(cx)),
            Act::TakeJoinedBack => front.update(cx, |document, cx| {
                document.takes_back_what_was_joined(window, cx);
            }),
            Act::KeepAllMine | Act::KeepMine => front.update(cx, |document, cx| {
                document.picks(Pick::All(Choice::Ours), window, cx);
            }),
            Act::TakeAllOthers | Act::TakeOther => front.update(cx, |document, cx| {
                document.picks(Pick::All(Choice::Theirs), window, cx);
            }),
            Act::NextPlace => self.goes_to_a_place(1, cx),
            Act::PutEarlierBack => front.update(cx, |document, cx| {
                document.puts_the_earlier_text_back(window, cx);
            }),
            Act::LeaveTorn => front.update(cx, |document, cx| document.leaves_it_as_it_is(cx)),
            Act::PutAllBack => front.update(cx, |document, cx| {
                document.puts_back(None, window, cx);
            }),
            Act::LeaveIt => front.update(cx, |document, cx| document.leaves(None, cx)),
            Act::ShowRewritten => front.update(cx, |document, cx| {
                document.shows_what_was_rewritten(cx);
            }),
            Act::SweepBack | Act::ForgetTheSweep => {}
            Act::KeepMyFile | Act::TakeTheirFile | Act::DeleteTheFile => {
                self.takes_a_side(act, &path, cx);
            }
            Act::ShowTheMarks => front.update(cx, |document, cx| document.shows_the_marks(cx)),
            Act::TheFileIsSettled => self.settles_the_file(&front, window, cx),
            Act::StartServer
            | Act::NotHere
            | Act::StartAgain
            | Act::CopyLastWords
            | Act::CopyInstall
            | Act::DoNotShow => self.answers_about_the_server(act, &path, cx),
        }
    }
}
