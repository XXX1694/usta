use super::Fault;

const VARINT: u32 = 0;
const EIGHT_BYTES: u32 = 1;
const COUNTED: u32 = 2;
const FOUR_BYTES: u32 = 5;
const MORE: u8 = 0x80;

#[derive(Default)]
pub(in crate::android) struct Message(Vec<u8>);

impl Message {
    pub(in crate::android) fn number(mut self, field: u32, value: i64) -> Self {
        if value != 0 {
            self.key(field, VARINT);
            self.varint(value as u64);
        }
        self
    }

    pub(in crate::android) fn text(self, field: u32, value: &str) -> Self {
        self.counted(field, value.as_bytes())
    }

    pub(in crate::android) fn floats(self, field: u32, values: &[f32]) -> Self {
        let packed: Vec<u8> = values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        self.counted(field, &packed)
    }

    pub(in crate::android) fn nested(self, field: u32, inner: Message) -> Self {
        self.counted_always(field, &inner.0)
    }

    pub(in crate::android) fn done(self) -> Vec<u8> {
        self.0
    }

    fn counted(self, field: u32, bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            self
        } else {
            self.counted_always(field, bytes)
        }
    }

    fn counted_always(mut self, field: u32, bytes: &[u8]) -> Self {
        self.key(field, COUNTED);
        self.varint(bytes.len() as u64);
        self.0.extend_from_slice(bytes);
        self
    }

    fn key(&mut self, field: u32, kind: u32) {
        self.varint(u64::from((field << 3) | kind));
    }

    fn varint(&mut self, mut value: u64) {
        while value >= u64::from(MORE) {
            self.0.push(value as u8 | MORE);
            value >>= 7;
        }
        self.0.push(value as u8);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::android) enum Value<'a> {
    Number(u64),
    Bytes(&'a [u8]),
    Other,
}

pub(in crate::android) struct Fields<'a>(pub(in crate::android) &'a [u8]);

impl<'a> Fields<'a> {
    pub(in crate::android) fn read(
        mut self,
        mut each: impl FnMut(u32, Value<'a>) -> Result<(), Fault>,
    ) -> Result<(), Fault> {
        while !self.0.is_empty() {
            let key = self.varint()?;
            let field = u32::try_from(key >> 3).map_err(|_| garbled())?;
            let value = match (key & 7) as u32 {
                VARINT => Value::Number(self.varint()?),
                COUNTED => {
                    let length = usize::try_from(self.varint()?).map_err(|_| garbled())?;
                    Value::Bytes(self.take(length)?)
                }
                EIGHT_BYTES => self.take(8).map(|_| Value::Other)?,
                FOUR_BYTES => self.take(4).map(|_| Value::Other)?,
                _ => return Err(garbled()),
            };
            each(field, value)?;
        }
        Ok(())
    }

    fn varint(&mut self) -> Result<u64, Fault> {
        let mut value = 0;
        for shift in (0..64).step_by(7) {
            let byte = self.take(1)?.first().copied().unwrap_or_default();
            value |= u64::from(byte & !MORE) << shift;
            if byte & MORE == 0 {
                return Ok(value);
            }
        }
        Err(garbled())
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], Fault> {
        let (head, tail) = self.0.split_at_checked(length).ok_or_else(garbled)?;
        self.0 = tail;
        Ok(head)
    }
}

fn garbled() -> Fault {
    Fault::Silent("an unreadable message".to_owned())
}

pub(in crate::android) fn floats_in(packed: &[u8]) -> Vec<f32> {
    let words = packed.as_chunks::<4>().0;
    words.iter().map(|word| f32::from_le_bytes(*word)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_read_back_as_it_was_written() -> Result<(), Fault> {
        let bytes = Message::default()
            .number(1, 300)
            .number(2, 0)
            .number(3, -1)
            .text(4, "Уста")
            .nested(5, Message::default().floats(1, &[0.0, 90.0]))
            .done();
        let mut seen = Vec::new();
        Fields(&bytes).read(|field, value| {
            seen.push((field, value));
            Ok(())
        })?;
        assert_eq!(
            seen[..3],
            [
                (1, Value::Number(300)),
                (3, Value::Number(u64::MAX)),
                (4, Value::Bytes("Уста".as_bytes())),
            ]
        );
        let (5, Value::Bytes(inner)) = seen[3] else {
            return Err(garbled());
        };
        assert_eq!(floats_in(&inner[2..]), [0.0, 90.0]);
        Ok(())
    }

    #[test]
    fn a_message_that_is_cut_short_is_an_error_and_not_a_panic() {
        let whole = Message::default().text(4, "a long enough text").done();
        for length in 1..whole.len() {
            assert!(Fields(&whole[..length]).read(|_, _| Ok(())).is_err());
        }
        assert!(Fields(&[0xff; 12]).read(|_, _| Ok(())).is_err());
    }
}
