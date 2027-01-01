use ade_devices::live::{Area, Live};
use ade_devices::{Before, Device, DeviceError, Frame, Key, Loan, Node, Setting, Sketch, Target};

pub(super) struct Lent {
    device: Box<dyn Device>,
    give_back: Box<dyn Fn() -> Result<(), DeviceError> + Send>,
    loan: Option<Loan>,
}

impl Lent {
    pub(super) fn of(
        device: Box<dyn Device>,
        loan: Loan,
        give_back: impl Fn() -> Result<(), DeviceError> + Send + 'static,
    ) -> Self {
        Self {
            device,
            give_back: Box::new(give_back),
            loan: Some(loan),
        }
    }
}

impl Device for Lent {
    fn platform(&self) -> &'static str {
        self.device.platform()
    }

    fn label(&self) -> String {
        self.device.label()
    }

    fn lasting_name(&self) -> Option<String> {
        self.device.lasting_name()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        self.device.open(target)
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        self.device.tree()
    }

    fn sketch(&mut self) -> Result<Sketch, DeviceError> {
        self.device.sketch()
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.device.tap(target)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.device.type_text(text, into)
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.device.key(key)
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.device.swipe(from, to)
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.device.screenshot()
    }

    fn still(&mut self) -> Result<Frame, DeviceError> {
        self.device.still()
    }

    fn is_only_shown(&self) -> bool {
        self.device.is_only_shown()
    }

    fn frame(&mut self) -> Result<Option<Frame>, DeviceError> {
        self.device.frame()
    }

    fn rest(&mut self) {
        self.device.rest();
    }

    fn live(&self) -> Option<Live> {
        self.device.live()
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        self.device.place_of(target)
    }

    fn locate(&mut self, target: &Target) -> Option<Area> {
        self.device.locate(target)
    }

    fn is_loading(&mut self) -> bool {
        self.device.is_loading()
    }

    fn mood(&mut self) -> String {
        self.device.mood()
    }

    fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
        self.device.touch_size()
    }

    fn set(&mut self, setting: &Setting, app: &str) -> Result<Before, DeviceError> {
        self.device.set(setting, app)
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        self.device.put_back(before)
    }

    fn quit_app(&mut self, app: &str) -> Result<(), DeviceError> {
        self.device.quit_app(app)
    }

    fn problems(&mut self) -> Vec<String> {
        self.device.problems()
    }

    fn crashed(&mut self) -> bool {
        self.device.crashed()
    }

    fn lent(&self) -> bool {
        true
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        let stopped = self.device.stop();
        let given_back = (self.give_back)();
        if given_back.is_err()
            && let Some(loan) = self.loan.take()
        {
            loan.stays_owed();
        }
        given_back.and(stopped)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ade_devices::{Device, DeviceError, Frame, Key, Loans, Node, Target};

    use super::Lent;

    struct Phone;

    impl Device for Phone {
        fn platform(&self) -> &'static str {
            "ios"
        }

        fn label(&self) -> String {
            "phone".to_owned()
        }

        fn open(&mut self, _: &str) -> Result<(), DeviceError> {
            Ok(())
        }

        fn tree(&mut self) -> Result<Node, DeviceError> {
            Ok(Node::new("screen"))
        }

        fn tap(&mut self, _: &Target) -> Result<(), DeviceError> {
            Ok(())
        }

        fn type_text(&mut self, _: &str, _: Option<&str>) -> Result<(), DeviceError> {
            Ok(())
        }

        fn key(&mut self, _: Key) -> Result<(), DeviceError> {
            Ok(())
        }

        fn swipe(&mut self, _: (i32, i32), _: (i32, i32)) -> Result<(), DeviceError> {
            Ok(())
        }

        fn screenshot(&mut self) -> Result<Frame, DeviceError> {
            Ok(Frame::png(Vec::new()))
        }

        fn touch_size(&mut self) -> Result<(i32, i32), DeviceError> {
            Ok((402, 874))
        }

        fn stop(&mut self) -> Result<(), DeviceError> {
            Ok(())
        }
    }

    #[test]
    fn a_device_that_did_not_go_off_is_still_owed_when_usta_quits() {
        for (goes_off, still_owed) in [(false, 1), (true, 0)] {
            let loans = Loans::default();
            let tried = Arc::new(AtomicUsize::new(0));
            let again = Arc::clone(&tried);
            let loan = loans.lend(move || {
                again.fetch_add(1, Ordering::SeqCst);
            });
            let mut lent = Lent::of(Box::new(Phone), loan, move || {
                if goes_off {
                    return Ok(());
                }
                Err(DeviceError::TimedOut("the shutdown".to_owned()))
            });

            assert_eq!(lent.stop().is_ok(), goes_off);
            drop(lent);

            assert_eq!(loans.outstanding(), still_owed);
            loans.call_in();
            assert_eq!(tried.load(Ordering::SeqCst), still_owed);
        }
    }

    #[test]
    fn a_device_booted_by_usta_takes_touches_like_any_other() {
        let loan = Loans::default().lend(|| {});
        let mut lent = Lent::of(Box::new(Phone), loan, || Ok(()));

        assert!(matches!(lent.touch_size(), Ok((402, 874))));
    }
}
