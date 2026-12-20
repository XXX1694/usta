use std::path::Path;

use ade_core::Surface;
use serde_json::Value;

use crate::detect::Finding;
use crate::suggest::Part;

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

const NODE: &str = "Node";

pub(crate) fn labels() -> impl Iterator<Item = &'static str> {
    MOBILE
        .iter()
        .chain(&WEB)
        .chain(&SERVER)
        .map(|(_, label)| *label)
        .chain([NODE])
}

const PORTS: [(&str, u16); 8] = [
    ("Next.js", 3000),
    ("Nuxt", 3000),
    ("SvelteKit", 5173),
    ("Angular", 4200),
    ("Astro", 4321),
    ("Vue", 5173),
    ("Svelte", 5173),
    ("Vite", 5173),
];
const TYPECHECKS: [&str; 4] = ["typecheck", "type-check", "check-types", "tsc"];
const PLACEHOLDER_TEST: &str = "no test specified";

fn manifest(folder: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(folder.join("package.json")).ok()?;
    Some(serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn depends(manifest: &Value, name: &str) -> bool {
    ["dependencies", "devDependencies", "peerDependencies"]
        .iter()
        .any(|section| {
            manifest
                .get(section)
                .and_then(|deps| deps.get(name))
                .is_some()
        })
}

fn manager(folder: &Path) -> &'static str {
    let locks = [
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
        ("bun.lockb", "bun"),
        ("bun.lock", "bun"),
    ];
    locks
        .into_iter()
        .find(|(lock, _)| folder.join(lock).exists())
        .map_or("npm", |(_, manager)| manager)
}

pub(crate) fn defaults(folder: &Path, label: &str, web: bool) -> Part {
    let Some(manifest) = manifest(folder) else {
        return Part::default();
    };
    let manager = manager(folder);
    let script = |name: &str| {
        manifest
            .get("scripts")
            .and_then(|scripts| scripts.get(name))
            .and_then(Value::as_str)
    };
    let mut part = Part {
        setup: Some(format!("{manager} install")),
        ..Part::default()
    };
    if script("lint").is_some() {
        part.check("lint", format!("{manager} run lint"));
    }
    if let Some(name) = TYPECHECKS.into_iter().find(|name| script(name).is_some()) {
        part.check("typecheck", format!("{manager} run {name}"));
    }
    if script("test").is_some_and(|line| !line.contains(PLACEHOLDER_TEST)) {
        part.check("test", format!("{manager} run test"));
    }
    part.dev = ["dev", "start"]
        .into_iter()
        .find(|name| script(name).is_some())
        .map(|name| format!("{manager} run {name}"));
    if web && part.dev.is_some() {
        let port = match label {
            "React" if depends(&manifest, "vite") => 5173,
            "React" => 3000,
            other => PORTS
                .into_iter()
                .find(|(known, _)| *known == other)
                .map_or(3000, |(_, port)| port),
        };
        part.preview = Some(format!("http://localhost:{port}"));
    }
    part
}

pub(crate) fn inspect(folder: &Path) -> Option<Finding> {
    let manifest = manifest(folder)?;
    let depends = |name: &str| depends(&manifest, name);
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
    let label = first(&SERVER).unwrap_or(NODE);
    Some(Finding::new(label, [Surface::Runtime]))
}
