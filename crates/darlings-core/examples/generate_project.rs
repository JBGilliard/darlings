//! Makes a synthetic project for performance tests.
//!
//! Usage: `cargo run --release -p darlings-core --example generate_project -- <folder> [words] [scenes]`
//!
//! The default is 500,000 words in 2,000 scenes. The binder has 10 parts, 10
//! chapters in each part, and the scenes spread over the chapters. The text is
//! made of invented words, so the project holds no text of a real person.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use darlings_format::{
    Attributes, Id, Manifest, Node, NodeContent, Parent, ProjectContents, Scene, Section, write,
};

const SYLLABLES: [&str; 24] = [
    "an", "bor", "cal", "dem", "el", "fen", "gar", "hal", "is", "jor", "kel", "lun", "mar", "nor",
    "or", "pel", "quin", "rhen", "sal", "tor", "ul", "ven", "wyn", "zar",
];
const PARTS: usize = 10;
const CHAPTERS_PER_PART: usize = 10;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
}

fn word(random: &mut Random) -> String {
    let count = 1 + random.below(3);
    (0..count)
        .map(|_| SYLLABLES[random.below(24) as usize])
        .collect()
}

fn text(random: &mut Random, words: usize) -> String {
    let mut out = String::new();
    let mut remaining = words;
    while remaining > 0 {
        let paragraph = remaining.min(40 + random.below(60) as usize);
        let mut line = String::new();
        for index in 0..paragraph {
            if index > 0 {
                line.push(' ');
            }
            let next = word(random);
            if random.below(40) == 0 {
                line.push_str(&format!("*{next}*"));
            } else {
                line.push_str(&next);
            }
            if index + 1 == paragraph || random.below(12) == 0 {
                line.push('.');
            }
        }
        out.push_str(&line);
        out.push_str("\n\n");
        remaining -= paragraph;
    }
    out.trim_end().to_owned() + "\n"
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(folder) = args.first() else {
        eprintln!("usage: generate_project <folder> [words] [scenes]");
        return ExitCode::FAILURE;
    };
    let words: usize = args
        .get(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(500_000);
    let scenes: usize = args
        .get(2)
        .and_then(|text| text.parse().ok())
        .unwrap_or(2_000);
    let mut random = Random(0x9E37_79B9_7F4A_7C15);

    let mut contents = ProjectContents::new(Manifest::new("A very long book"));
    let mut chapters = Vec::new();
    for part in 0..PARTS {
        let part_id = Id::generate();
        contents.manifest.binder.push(Node {
            id: part_id.clone(),
            parent: Parent::Section(Section::Manuscript),
            content: NodeContent::Folder(Attributes::titled(format!("Part {}", part + 1))),
            unknown: Vec::new(),
        });
        for chapter in 0..CHAPTERS_PER_PART {
            let chapter_id = Id::generate();
            contents.manifest.binder.push(Node {
                id: chapter_id.clone(),
                parent: Parent::Folder(part_id.clone()),
                content: NodeContent::Folder(Attributes::titled(format!(
                    "Chapter {}",
                    chapter + 1
                ))),
                unknown: Vec::new(),
            });
            chapters.push(chapter_id);
        }
    }
    let words_per_scene = words / scenes.max(1);
    for index in 0..scenes {
        let mut scene = Scene::new(format!("Scene {}", index + 1));
        scene.body = text(&mut random, words_per_scene);
        contents.manifest.binder.push(Node {
            id: scene.id.clone(),
            parent: Parent::Folder(chapters[index * chapters.len() / scenes].clone()),
            content: NodeContent::Scene,
            unknown: Vec::new(),
        });
        contents.scenes.insert(scene.id.clone(), scene);
    }
    match write(&PathBuf::from(folder), &contents) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
