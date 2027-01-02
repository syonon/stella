use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::path::Path;
use toml::Table;

#[test]
fn workspace_lints_cannot_be_relaxed() {
    let root = include_str!("../Cargo.toml").parse::<Table>().unwrap();
    let core = include_str!("../crates/stella-core/Cargo.toml")
        .parse::<Table>()
        .unwrap();
    for package in [&root, &core] {
        assert_eq!(package["lints"]["workspace"].as_bool(), Some(true));
    }
    check_lints(&root);
}

#[test]
#[should_panic(expected = "restore clippy::unwrap_used")]
fn detects_a_downgraded_lint() {
    let mut root = include_str!("../Cargo.toml").parse::<Table>().unwrap();
    root["workspace"]["lints"]["clippy"]["unwrap_used"] = "warn".into();
    check_lints(&root);
}

fn check_lints(root: &Table) {
    let lints = &root["workspace"]["lints"];
    assert_eq!(lints["rust"]["unsafe_code"].as_str(), Some("forbid"));
    assert!(matches!(
        lints["rust"]["unused_must_use"].as_str(),
        Some("deny" | "forbid")
    ));
    for name in [
        "allow_attributes",
        "allow_attributes_without_reason",
        "ignore_without_reason",
    ] {
        assert_eq!(lints["clippy"][name].as_str(), Some("forbid"), "{name}");
    }
    for name in [
        "dbg_macro",
        "disallowed_methods",
        "expect_used",
        "panic",
        "todo",
        "unimplemented",
        "unwrap_used",
    ] {
        assert!(
            matches!(lints["clippy"][name].as_str(), Some("deny" | "forbid")),
            "restore clippy::{name}"
        );
    }
}

#[test]
fn file_and_process_apis_remain_restricted() {
    let config = include_str!("../clippy.toml").parse::<Table>().unwrap();
    let banned = config["disallowed-methods"].as_array().unwrap();
    let paths: Vec<_> = banned
        .iter()
        .filter_map(|entry| entry.as_str().or_else(|| entry.get("path")?.as_str()))
        .collect();
    for api in [
        "std::fs::read",
        "std::fs::read_to_string",
        "std::fs::write",
        "std::fs::rename",
        "std::fs::copy",
        "std::fs::remove_file",
        "std::fs::File::open",
        "std::fs::File::create",
        "std::fs::OpenOptions::open",
        "std::process::Command::new",
    ] {
        assert!(paths.contains(&api), "restore {api} in clippy.toml");
    }
}

fn restricted_attribute(tokens: TokenStream) -> Option<&'static str> {
    let mut tokens = tokens.into_iter();
    let TokenTree::Ident(name) = tokens.next()? else {
        return None;
    };
    if name == "allow" {
        return Some("replace allow with a narrowly scoped expect and explain the reason");
    }
    if name == "ignore" {
        return Some("remove ignore and make the test runnable");
    }
    let TokenTree::Group(args) = tokens.next()? else {
        return None;
    };
    if name == "expect" {
        let explained = args.stream().into_iter().any(|token| {
            matches!(token, TokenTree::Literal(value) if !value.to_string().trim_matches('"').trim().is_empty())
        });
        return (!explained).then_some("supply a nonempty reason for expect");
    }
    if name == "cfg_attr" {
        let args: Vec<_> = args.stream().into_iter().collect();
        return args
            .split(|token| matches!(token, TokenTree::Punct(p) if p.as_char() == ','))
            .skip(1)
            .find_map(|attr| restricted_attribute(attr.iter().cloned().collect()));
    }
    None
}

fn suppressed(tokens: TokenStream) -> Option<&'static str> {
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                tokens.next_if(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == '!'));
                if let Some(TokenTree::Group(attr)) = tokens.peek()
                    && attr.delimiter() == Delimiter::Bracket
                    && let Some(found) = restricted_attribute(attr.stream())
                {
                    return Some(found);
                }
            }
            TokenTree::Group(group) => {
                if let Some(found) = suppressed(group.stream()) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn check_sources(dir: &Path) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check_sources(&path);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            #[expect(
                clippy::disallowed_methods,
                reason = "This test inspects Rust sources without executing them"
            )]
            let source = std::fs::read_to_string(&path).unwrap();
            if let Some(message) = suppressed(source.parse().unwrap()) {
                panic!("{}: {message}", path.display());
            }
        }
    }
}

#[test]
fn no_silent_lint_or_test_suppression() {
    for package in [Path::new("."), Path::new("crates/stella-core")] {
        check_sources(&package.join("src"));
        for dir in ["tests", "examples", "benches"] {
            let path = package.join(dir);
            if path.try_exists().unwrap() {
                check_sources(&path);
            }
        }
    }
}

#[test]
fn detects_attributes_but_not_examples() {
    for example in [
        "#![allow(dead_code, reason = \"why\")]",
        "#[ignore = \"later\"]",
        "#[cfg_attr(test, inline, ignore)]",
        "#[expect(dead_code)]",
        "#[expect(dead_code, reason = \"  \")]",
    ] {
        assert!(suppressed(example.parse().unwrap()).is_some(), "{example}");
    }
    let examples = "// #[ignore]\n #[expect(dead_code, reason = \"fixture\")] const EXAMPLE: &str = \"#[allow(dead_code)]\";";
    assert_eq!(suppressed(examples.parse().unwrap()), None);
}
