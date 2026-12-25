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
const DEAF_TO_PORT: [&str; 3] = ["vite", "astro", "ng"];
const SEVERAL_COMMANDS: [char; 5] = ['&', '|', ';', '`', '$'];
const OWN_PORT: [&str; 2] = ["--port", " -p"];
const SETTINGS: [&str; 10] = [
    "vite.config.ts",
    "vite.config.js",
    "vite.config.mts",
    "vite.config.mjs",
    "vite.config.cts",
    "vite.config.cjs",
    "astro.config.mjs",
    "astro.config.ts",
    "astro.config.js",
    "angular.json",
];
const NO_POSIX: &str = "fish";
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

fn has_to_be_told_its_port(folder: &Path, line: &str) -> bool {
    let program = line.split_whitespace().next().unwrap_or_default();
    let is_plain = !line.contains(SEVERAL_COMMANDS);
    let has_its_own = OWN_PORT.iter().any(|named| line.contains(named));
    let is_set = SETTINGS.iter().any(|name| {
        std::fs::read_to_string(folder.join(name))
            .is_ok_and(|text| text.contains("port\":") || text.contains("port:"))
    });
    let is_understood = std::env::var("SHELL").map_or(true, |shell| !shell.ends_with(NO_POSIX));
    DEAF_TO_PORT.contains(&program) && is_plain && !has_its_own && !is_set && is_understood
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
    let started = ["dev", "start"]
        .into_iter()
        .find_map(|name| Some((name, script(name)?)));
    part.dev = started.map(|(name, _)| format!("{manager} run {name}"));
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
        let is_told = started.is_some_and(|(_, line)| has_to_be_told_its_port(folder, line));
        if let Some(dev) = part.dev.as_mut().filter(|_| is_told) {
            let dashes = if manager == "npm" { "-- " } else { "" };
            dev.push_str(&format!(" {dashes}--port ${{USTA_PORT:-{port}}}"));
        }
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
