use std::path::Path;

use ade_core::Surface;
use serde_json::Value;

use crate::detect::Finding;

const MOBILE: [(&str, &str); 2] = [("expo", "Expo"), ("react-native", "React Native")];
const WEB: [(&str, &str); 9] = [
    ("next", "Next.js"),
    ("nuxt", "Nuxt"),
    ("@sveltejs/kit", "SvelteKit"),
    ("@angular/core", "Angular"),
    ("astro", "Astro"),
    ("vue", "Vue"),
    ("svelte", "Svelte"),
    ("react", "React"),
    ("vite", "Vite"),
];
const SERVER: [(&str, &str); 5] = [
    ("@nestjs/core", "NestJS"),
    ("express", "Express"),
    ("fastify", "Fastify"),
    ("hono", "Hono"),
    ("koa", "Koa"),
];

pub(crate) fn inspect(folder: &Path) -> Option<Finding> {
    let manifest = std::fs::read_to_string(folder.join("package.json")).ok()?;
    let manifest: Value = serde_json::from_str(&manifest).unwrap_or(Value::Null);
    let depends = |name: &str| {
        ["dependencies", "devDependencies", "peerDependencies"]
            .iter()
            .any(|section| {
                manifest
                    .get(section)
                    .and_then(|deps| deps.get(name))
                    .is_some()
            })
    };
    let first = |table: &[(&str, &'static str)]| {
        table
            .iter()
            .find(|(package, _)| depends(package))
            .map(|(_, label)| *label)
    };
    if let Some(label) = first(&MOBILE) {
        return Some(Finding::new(label, [Surface::IosSim, Surface::Android]));
    }
    if let Some(label) = first(&WEB) {
        return Some(Finding::new(label, [Surface::Web]));
    }
    let label = first(&SERVER).unwrap_or("Node");
    Some(Finding::new(label, [Surface::Runtime]))
}
