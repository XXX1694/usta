use crate::bill::Key;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flat {
    pub name: String,
    pub area: u32,
    pub persons: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Register {
    flats: Vec<Flat>,
}

impl Flat {
    pub fn new(name: &str, area: u32, persons: u32) -> Flat {
        Flat {
            name: name.to_string(),
            area,
            persons,
        }
    }

    pub fn weight(&self, key: Key) -> u32 {
        match key {
            Key::Area => self.area,
            Key::Persons => self.persons,
            Key::Flat => 1,
        }
    }
}

impl Register {
    pub fn flats(&self) -> &[Flat] {
        &self.flats
    }

    pub fn contains(&self, name: &str) -> bool {
        self.flats.iter().any(|flat| flat.name == name)
    }

    pub fn add(&mut self, flat: Flat) -> bool {
        let is_new = !self.contains(&flat.name);
        if is_new {
            self.flats.push(flat);
        }
        is_new
    }

    pub fn set_persons(&mut self, name: &str, persons: u32) -> bool {
        match self.flats.iter_mut().find(|flat| flat.name == name) {
            Some(flat) => {
                flat.persons = persons;
                true
            }
            None => false,
        }
    }
}
