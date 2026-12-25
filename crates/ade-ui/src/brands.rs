use std::sync::{Arc, LazyLock};

use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Image, ImageFormat, Pixels, img};

use crate::look::ActiveLook as _;
use crate::marks::stack_icon;
use crate::widgets::glyph;

struct Art {
    label: &'static str,
    colour: &'static [u8],
    mono: &'static [u8],
}

const fn art(label: &'static str, colour: &'static [u8], mono: &'static [u8]) -> Art {
    Art {
        label,
        colour,
        mono,
    }
}

const FLUTTER: &[u8] = include_bytes!("../assets/brands/flutter.svg");
const DART: &[u8] = include_bytes!("../assets/brands/dart.svg");
const XCODE: &[u8] = include_bytes!("../assets/brands/xcode.svg");
const SWIFT: &[u8] = include_bytes!("../assets/brands/swift.svg");
const ANDROID: &[u8] = include_bytes!("../assets/brands/android.svg");
const GRADLE: &[u8] = include_bytes!("../assets/brands/gradle.svg");
const EXPO: &[u8] = include_bytes!("../assets/brands/expo.svg");
const REACT: &[u8] = include_bytes!("../assets/brands/react.svg");
const NEXTJS: &[u8] = include_bytes!("../assets/brands/nextjs.svg");
const NUXT: &[u8] = include_bytes!("../assets/brands/nuxt.svg");
const SVELTE: &[u8] = include_bytes!("../assets/brands/svelte.svg");
const ANGULAR: &[u8] = include_bytes!("../assets/brands/angular.svg");
const ASTRO: &[u8] = include_bytes!("../assets/brands/astro.svg");
const VUE: &[u8] = include_bytes!("../assets/brands/vue.svg");
const VITE: &[u8] = include_bytes!("../assets/brands/vite.svg");
const NESTJS: &[u8] = include_bytes!("../assets/brands/nestjs.svg");
const EXPRESS: &[u8] = include_bytes!("../assets/brands/express.svg");
const FASTIFY: &[u8] = include_bytes!("../assets/brands/fastify.svg");
const HONO: &[u8] = include_bytes!("../assets/brands/hono.svg");
const KOA: &[u8] = include_bytes!("../assets/brands/koa.svg");
const NODE: &[u8] = include_bytes!("../assets/brands/node.svg");
const RUST: &[u8] = include_bytes!("../assets/brands/rust.svg");
const GO: &[u8] = include_bytes!("../assets/brands/go.svg");
const PYTHON: &[u8] = include_bytes!("../assets/brands/python.svg");
const DJANGO: &[u8] = include_bytes!("../assets/brands/django.svg");
const RUBY: &[u8] = include_bytes!("../assets/brands/ruby.svg");
const PHP: &[u8] = include_bytes!("../assets/brands/php.svg");
const MAVEN: &[u8] = include_bytes!("../assets/brands/maven.svg");

const FLUTTER_MONO: &[u8] = include_bytes!("../assets/brands/mono/flutter.svg");
const DART_MONO: &[u8] = include_bytes!("../assets/brands/mono/dart.svg");
const XCODE_MONO: &[u8] = include_bytes!("../assets/brands/mono/xcode.svg");
const SWIFT_MONO: &[u8] = include_bytes!("../assets/brands/mono/swift.svg");
const ANDROID_MONO: &[u8] = include_bytes!("../assets/brands/mono/android.svg");
const NEXTJS_MONO: &[u8] = include_bytes!("../assets/brands/mono/nextjs.svg");
const SVELTE_MONO: &[u8] = include_bytes!("../assets/brands/mono/svelte.svg");
const ANGULAR_MONO: &[u8] = include_bytes!("../assets/brands/mono/angular.svg");
const ASTRO_MONO: &[u8] = include_bytes!("../assets/brands/mono/astro.svg");
const VUE_MONO: &[u8] = include_bytes!("../assets/brands/mono/vue.svg");
const VITE_MONO: &[u8] = include_bytes!("../assets/brands/mono/vite.svg");
const FASTIFY_MONO: &[u8] = include_bytes!("../assets/brands/mono/fastify.svg");
const NODE_MONO: &[u8] = include_bytes!("../assets/brands/mono/node.svg");
const PYTHON_MONO: &[u8] = include_bytes!("../assets/brands/mono/python.svg");
const RUBY_MONO: &[u8] = include_bytes!("../assets/brands/mono/ruby.svg");
const PHP_MONO: &[u8] = include_bytes!("../assets/brands/mono/php.svg");
const MAVEN_MONO: &[u8] = include_bytes!("../assets/brands/mono/maven.svg");
const GO_MONO: &[u8] = include_bytes!("../assets/brands/mono/go.svg");

const ART: [Art; 31] = [
    art("Flutter", FLUTTER, FLUTTER_MONO),
    art("Dart", DART, DART_MONO),
    art("Xcode", XCODE, XCODE_MONO),
    art("Swift", SWIFT, SWIFT_MONO),
    art("SwiftUI", SWIFT, SWIFT_MONO),
    art("Android", ANDROID, ANDROID_MONO),
    art("Gradle", GRADLE, GRADLE),
    art("Expo", EXPO, EXPO),
    art("React Native", REACT, REACT),
    art("Next.js", NEXTJS, NEXTJS_MONO),
    art("Nuxt", NUXT, NUXT),
    art("SvelteKit", SVELTE, SVELTE_MONO),
    art("Angular", ANGULAR, ANGULAR_MONO),
    art("Astro", ASTRO, ASTRO_MONO),
    art("Vue", VUE, VUE_MONO),
    art("Svelte", SVELTE, SVELTE_MONO),
    art("Vite", VITE, VITE_MONO),
    art("React", REACT, REACT),
    art("NestJS", NESTJS, NESTJS),
    art("Express", EXPRESS, EXPRESS),
    art("Fastify", FASTIFY, FASTIFY_MONO),
    art("Hono", HONO, HONO),
    art("Koa", KOA, KOA),
    art("Node", NODE, NODE_MONO),
    art("Rust", RUST, RUST),
    art("Go", GO, GO_MONO),
    art("Python", PYTHON, PYTHON_MONO),
    art("Django", DJANGO, DJANGO),
    art("Ruby", RUBY, RUBY_MONO),
    art("PHP", PHP, PHP_MONO),
    art("Maven", MAVEN, MAVEN_MONO),
];

const CLIENT: [&str; 7] = [
    "Flutter",
    "Xcode",
    "Swift",
    "SwiftUI",
    "Android",
    "Expo",
    "React Native",
];
const WEB: [&str; 9] = [
    "Next.js",
    "Nuxt",
    "SvelteKit",
    "Angular",
    "Astro",
    "Vue",
    "Svelte",
    "Vite",
    "React",
];
const SERVER: [&str; 6] = ["NestJS", "Express", "Fastify", "Hono", "Koa", "Django"];

const PALE: [(&str, &str); 3] = [
    ("#ececee", "#2b2b2d"),
    ("#ececec", "#2b2b2b"),
    ("#d4d4d4", "#3a3a3a"),
];
const INSIDE: (&str, &str) = ("#151517", "#f4f4f6");
const DARK_ALREADY: &str = "Next.js";

static IMAGES: LazyLock<Vec<Arc<Image>>> = LazyLock::new(|| {
    let images = ART.iter().map(|art| image(art.colour.to_vec()));
    images.collect()
});

static ON_LIGHT: LazyLock<Vec<Arc<Image>>> = LazyLock::new(|| {
    let images = ART.iter().map(|art| image(on_light(art)));
    images.collect()
});

fn image(svg: Vec<u8>) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, svg))
}

fn on_light(art: &Art) -> Vec<u8> {
    let svg = String::from_utf8_lossy(art.colour).into_owned();
    if art.label == DARK_ALREADY {
        return svg.into_bytes();
    }
    let (inside, turned) = INSIDE;
    let svg = svg.replace(inside, turned);
    let turned = PALE
        .iter()
        .fold(svg, |svg, (pale, dark)| svg.replace(pale, dark));
    turned.into_bytes()
}

fn rank(part: &str) -> u8 {
    if CLIENT.contains(&part) {
        0
    } else if WEB.contains(&part) {
        1
    } else if SERVER.contains(&part) {
        2
    } else {
        3
    }
}

fn lead(stack: Option<&str>) -> Option<usize> {
    stack?
        .split(" + ")
        .enumerate()
        .filter_map(|(order, part)| {
            ART.iter()
                .position(|art| art.label == part)
                .map(|index| (rank(part), order, index))
        })
        .min()
        .map(|(_, _, index)| index)
}

pub fn stack_mark(stack: Option<&str>, size: Pixels, cx: &App) -> AnyElement {
    let images = match cx.look().is_dark {
        true => &IMAGES,
        false => &ON_LIGHT,
    };
    match lead(stack).and_then(|index| images.get(index)) {
        Some(image) => img(Arc::clone(image))
            .flex_none()
            .size(size)
            .into_any_element(),
        None => glyph(stack_icon(stack), size, false, cx).into_any_element(),
    }
}

pub fn command_icon(stack: Option<&str>) -> Icon {
    match lead(stack).and_then(|index| ART.get(index)) {
        Some(art) => Icon::default().data(art.mono),
        None => Icon::new(stack_icon(stack)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(stack: &str) -> Option<&'static str> {
        lead(Some(stack))
            .and_then(|index| ART.get(index))
            .map(|art| art.label)
    }

    #[test]
    fn every_detected_stack_has_a_logo() {
        let detected = ade_project::stack_labels();
        assert!(!detected.is_empty());
        for label in detected {
            assert_eq!(shown(label), Some(label));
        }
    }

    #[test]
    fn a_composite_stack_shows_the_client_before_the_web_the_server_and_the_language() {
        assert_eq!(shown("Go + Flutter"), Some("Flutter"));
        assert_eq!(shown("Rust + NestJS + React"), Some("React"));
        assert_eq!(shown("Python + Django"), Some("Django"));
        assert_eq!(shown("Hono + Node"), Some("Hono"));
        assert_eq!(lead(None), None);
        assert_eq!(lead(Some("Elixir")), None);
    }

    #[test]
    fn two_parts_of_one_kind_keep_the_order_of_the_stack() {
        assert_eq!(shown("Vue + React"), Some("Vue"));
        assert_eq!(shown("React + Vue"), Some("React"));
    }

    #[test]
    fn every_logo_is_an_svg_and_the_colour_ones_declare_their_size() {
        for art in &ART {
            let colour = std::str::from_utf8(art.colour).unwrap();
            let mono = std::str::from_utf8(art.mono).unwrap();
            assert!(colour.starts_with("<svg"), "{}", art.label);
            assert!(
                colour.contains(r#"width="64" height="64""#),
                "{}",
                art.label
            );
            assert!(mono.starts_with("<svg"), "{}", art.label);
            assert!(!colour.contains("<script") && !mono.contains("<script"));
        }
    }
}
