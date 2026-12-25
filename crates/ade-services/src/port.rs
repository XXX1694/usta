pub(crate) const MOST_IN_A_RANGE: u16 = 64;
const HERE_ONLY: [&str; 2] = ["::1", "localhost"];
const HERE_ONLY_BEGINS: &str = "127.";
const SECURE: [u16; 2] = [443, 8443];
const PAGES: [u16; 17] = [
    80, 443, 1313, 3000, 3001, 4000, 4200, 4321, 5000, 5001, 5173, 5174, 5601, 9000, 9001, 9090,
    15672,
];
const MORE_PAGES: std::ops::RangeInclusive<u16> = 8000..=8999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Port {
    pub published: u16,
    pub target: u16,
    pub is_open_to_the_network: bool,
}

impl Port {
    pub fn is_a_page(&self) -> bool {
        PAGES.contains(&self.target) || MORE_PAGES.contains(&self.target)
    }

    pub fn address(&self) -> String {
        format!("localhost:{}", self.published)
    }

    pub fn page(&self) -> String {
        let scheme = if SECURE.contains(&self.target) {
            "https"
        } else {
            "http"
        };
        format!("{scheme}://{}", self.address())
    }
}

pub(crate) fn ports_in(told: &str) -> Vec<Port> {
    let mut ports: Vec<Port> = Vec::new();
    for port in told.split(',').flat_map(|part| published(part.trim())) {
        merge(&mut ports, port);
    }
    ports
}

pub(crate) fn merge(ports: &mut Vec<Port>, port: Port) {
    let same = ports
        .iter_mut()
        .find(|known| (known.published, known.target) == (port.published, port.target));
    match same {
        Some(known) => known.is_open_to_the_network |= port.is_open_to_the_network,
        None => ports.push(port),
    }
}

pub(crate) fn is_seen_from_outside(address: &str) -> bool {
    let bare = address.trim_start_matches('[').trim_end_matches(']');
    !(bare.starts_with(HERE_ONLY_BEGINS) || HERE_ONLY.contains(&bare))
}

fn published(part: &str) -> Vec<Port> {
    let read = || {
        let (outside, inside) = part.split_once("->")?;
        let (address, outside) = outside.rsplit_once(':')?;
        let inside = inside.split_once('/').map_or(inside, |(inside, _)| inside);
        let (first, last) = range(outside)?;
        let (target, _) = range(inside)?;
        let is_open_to_the_network = is_seen_from_outside(address);
        let many = last.checked_sub(first)?.min(MOST_IN_A_RANGE);
        let ports = (0..=many).filter_map(|step| {
            Some(Port {
                published: first.checked_add(step)?,
                target: target.checked_add(step)?,
                is_open_to_the_network,
            })
        });
        Some(ports.collect())
    };
    read().unwrap_or_default()
}

pub(crate) fn range(told: &str) -> Option<(u16, u16)> {
    let (first, last) = told.split_once('-').unwrap_or((told, told));
    Some((first.parse().ok()?, last.parse().ok()?))
}
