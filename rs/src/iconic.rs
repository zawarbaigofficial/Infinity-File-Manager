
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::f64::consts::PI;

use gtk::cairo::{self, Context};
use gtk::glib;

use crate::draw::{fill, paint_a, rrect, setc, Pt};
use crate::model::Entry;
use crate::theme::*;

#[path = "icon_data.rs"]
mod data;

pub struct Logo {
    pub name: &'static str,
    pub svg: &'static [u8],
    pub mono: Option<&'static [u8]>,
    pub brand: Col,
}

pub fn logo(name: &str) -> Option<&'static Logo> {
    data::LOGOS.binary_search_by(|l| l.name.cmp(name)).ok().map(|i| &data::LOGOS[i])
}

pub fn for_file(name: &str, ext: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    by_name(&n).or_else(|| by_ext(ext)).filter(|d| logo(d).is_some())
}

pub fn for_dir(name: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    Some(match n.as_str() {
        ".git" => "git",
        ".github" => "github",
        ".gitlab" => "gitlab",
        ".circleci" => "circleci",
        ".vscode" => "vscode",
        ".vscode-oss" => "vscodium",
        ".zed" | "zed" => "zed",
        ".cursor" => "cursor",
        ".idea" => "intellij",
        ".claude" => "claude",
        ".codex" => "codex",
        "node_modules" | ".nvm" | ".node-gyp" => "nodejs",
        ".npm" => "npm",
        ".yarn" => "yarn",
        ".pnpm-store" | "pnpm" => "pnpm",
        ".bun" => "bun",
        ".deno" | "deno" => "denojs",
        ".next" => "nextjs",
        ".nuxt" => "nuxtjs",
        ".svelte-kit" => "svelte",
        ".astro" => "astro",
        ".angular" => "angular",
        ".expo" => "expo",
        ".storybook" => "storybook",
        ".vercel" => "vercel",
        ".netlify" => "netlify",
        ".firebase" => "firebase",
        "supabase" => "supabase",
        "prisma" => "prisma",
        "__pycache__" | ".venv" | "venv" | ".pyenv" | ".ipython" | ".mypy_cache" | ".ruff_cache" => "python",
        ".pytest_cache" => "pytest",
        ".jupyter" | ".ipynb_checkpoints" => "jupyter",
        ".conda" | "anaconda3" | "miniconda3" | "miniforge3" => "anaconda",
        ".cargo" | ".rustup" => "rust",
        "go" | ".go" => "go",
        ".gradle" => "gradle",
        ".m2" => "maven",
        ".gem" | ".bundle" | ".rbenv" => "ruby",
        ".cabal" | ".stack" | ".ghcup" => "haskell",
        ".julia" => "julia",
        ".dotnet" => "dotnetcore",
        ".nuget" => "nuget",
        ".android" | "android" => "android",
        "ios" | ".swiftpm" => "apple",
        ".flutter" | ".dart_tool" | ".pub-cache" => "flutter",
        ".terraform" | ".terraform.d" => "terraform",
        ".docker" => "docker",
        ".kube" | ".minikube" => "kubernetes",
        ".helm" => "helm",
        ".vagrant" | ".vagrant.d" => "vagrant",
        ".ansible" => "ansible",
        ".aws" => "amazonwebservices",
        ".azure" => "azure",
        "gcloud" => "googlecloud",
        ".ssh" => "ssh",
        ".vim" => "vim",
        "nvim" => "neovim",
        ".emacs.d" | "emacs" => "emacs",
        "helix" => "helix",
        "hypr" => "hyprland",
        "fish" => "fish",
        ".oh-my-zsh" => "ohmyzsh",
        ".zsh" => "zsh",
        "tmux" | ".tmux" => "tmux",
        "starship" => "starship",
        ".ollama" => "ollama",
        ".huggingface" | "huggingface" => "huggingface",
        ".keras" => "keras",
        ".unity" | "unity" => "unity",
        ".godot" | "godot" => "godot",
        "blender" => "blender",
        "gimp" | ".gimp" => "gimp",
        "inkscape" => "inkscape",
        ".mozilla" | "firefox" => "firefox",
        "google-chrome" | "chromium" => "chrome",
        "vscodium" => "vscodium",
        "jetbrains" => "jetbrains",
        "slack" => "slack",
        _ => return None,
    })
    .filter(|d| logo(d).is_some())
}

fn by_name(n: &str) -> Option<&'static str> {
    let d = match n {
        "cargo.toml" | "cargo.lock" | "rust-toolchain" | "rust-toolchain.toml" | "rustfmt.toml" | ".rustfmt.toml"
        | "clippy.toml" | "build.rs" => "rust",
        "package.json" | ".nvmrc" | ".node-version" => "nodejs",
        "package-lock.json" | ".npmrc" | ".npmignore" | "npm-shrinkwrap.json" => "npm",
        "yarn.lock" | ".yarnrc" | ".yarnrc.yml" => "yarn",
        "pnpm-lock.yaml" | "pnpm-workspace.yaml" | ".pnpmfile.cjs" => "pnpm",
        "bun.lock" | "bun.lockb" | "bunfig.toml" => "bun",
        "deno.json" | "deno.jsonc" | "deno.lock" => "denojs",
        "tsconfig.json" | "jsconfig.json" => "typescript",
        "angular.json" => "angular",
        "nodemon.json" => "nodemon",
        "biome.json" | "biome.jsonc" => "biome",
        "turbo.json" => "turbo",
        "vercel.json" => "vercel",
        "netlify.toml" => "netlify",
        "firebase.json" | ".firebaserc" => "firebase",
        "requirements.txt" | "requirements-dev.txt" | "pyproject.toml" | "setup.py" | "setup.cfg" | "pipfile"
        | "pipfile.lock" | ".python-version" | "tox.ini" | "__init__.py" | "__main__.py" | ".pythonrc"
        | ".python_history" | "manifest.in" => "python",
        "poetry.lock" => "poetry",
        "uv.lock" => "uv",
        "pytest.ini" | "conftest.py" => "pytest",
        "manage.py" => "django",
        "gemfile" | "gemfile.lock" | "rakefile" | ".ruby-version" | ".rspec" | "config.ru" => "ruby",
        "composer.json" | "composer.lock" => "composer",
        "artisan" => "laravel",
        "go.mod" | "go.sum" | "go.work" | "go.work.sum" => "go",
        "mix.exs" | "mix.lock" => "elixir",
        "pubspec.yaml" | "pubspec.lock" | "analysis_options.yaml" => "dart",
        "build.zig" | "build.zig.zon" => "zig",
        "stack.yaml" | "cabal.project" => "haskell",
        "project.toml" | "manifest.toml" | "juliaproject.toml" => "julia",
        "flake.nix" | "flake.lock" | "default.nix" | "shell.nix" | "configuration.nix" => "nixos",
        "pkgbuild" | ".srcinfo" | "pacman.conf" | "makepkg.conf" | "mirrorlist" => "archlinux",
        "cmakelists.txt" | "cmakecache.txt" | "cmakepresets.json" => "cmake",
        "build.gradle" | "build.gradle.kts" | "settings.gradle" | "settings.gradle.kts" | "gradlew" | "gradlew.bat"
        | "gradle.properties" => "gradle",
        "pom.xml" | "mvnw" => "maven",
        "build.sbt" => "scala",
        "dockerfile" | "containerfile" | ".dockerignore" | "docker-compose.yml" | "docker-compose.yaml"
        | "compose.yml" | "compose.yaml" => "docker",
        "vagrantfile" => "vagrant",
        "jenkinsfile" => "jenkins",
        ".gitlab-ci.yml" => "gitlab",
        ".travis.yml" => "travis",
        "procfile" => "heroku",
        "chart.yaml" | "values.yaml" => "helm",
        "kustomization.yaml" | "kustomization.yml" => "kubernetes",
        ".terraform.lock.hcl" => "terraform",
        "workspace" | "workspace.bazel" | "module.bazel" | "build.bazel" | ".bazelrc" | ".bazelversion" => "bazel",
        ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitconfig" | ".gitkeep" | ".git-blame-ignore-revs"
        | ".mailmap" => "git",
        "codeowners" => "github",
        ".bashrc" | ".bash_profile" | ".bash_logout" | ".bash_history" | ".bash_aliases" | ".profile"
        | ".inputrc" => "bash",
        ".zshrc" | ".zshenv" | ".zprofile" | ".zlogin" | ".zlogout" | ".zsh_history" | ".p10k.zsh" => "zsh",
        "config.fish" | "fish_variables" | "fish_plugins" => "fish",
        ".vimrc" | ".gvimrc" | ".viminfo" | "vimrc" => "vim",
        "init.vim" | "lazy-lock.json" | "lazyvim.json" => "neovim",
        ".emacs" | "init.el" | "early-init.el" => "emacs",
        ".tmux.conf" | "tmux.conf" => "tmux",
        "starship.toml" => "starship",
        "nginx.conf" => "nginx",
        ".htaccess" | "httpd.conf" | "apache2.conf" => "apache",
        "known_hosts" | "authorized_keys" | "id_rsa" | "id_rsa.pub" | "id_ed25519" | "id_ed25519.pub"
        | "id_ecdsa" | "id_ecdsa.pub" | "sshd_config" | "ssh_config" => "ssh",
        "redis.conf" | "dump.rdb" => "redis",
        "dump.sql" => "mysql",
        ".editorconfig" => return None,
        "claude.md" | ".claude.json" => "claude",
        "agents.md" => "codex",
        "license" | "license.md" | "license.txt" | "copying" => return None,
        _ => "",
    };
    if !d.is_empty() {
        return Some(d);
    }
    const STEMS: &[(&str, &str)] = &[
        ("vite.config.", "vitejs"),
        ("vitest.config.", "vitest"),
        ("vitest.workspace.", "vitest"),
        ("webpack.", "webpack"),
        ("rollup.config.", "rollup"),
        ("tailwind.config.", "tailwindcss"),
        ("postcss.config.", "postcss"),
        (".postcssrc", "postcss"),
        ("babel.config.", "babel"),
        (".babelrc", "babel"),
        (".eslintrc", "eslint"),
        ("eslint.config.", "eslint"),
        (".eslintignore", "eslint"),
        ("jest.config.", "jest"),
        ("jest.setup.", "jest"),
        ("next.config.", "nextjs"),
        ("next-env.d.ts", "nextjs"),
        ("nuxt.config.", "nuxtjs"),
        ("svelte.config.", "svelte"),
        ("astro.config.", "astro"),
        ("remix.config.", "remix"),
        ("gatsby-", "gatsby"),
        ("quasar.config.", "quasar"),
        ("playwright.config.", "playwright"),
        ("cypress.config.", "cypressio"),
        ("karma.conf.", "karma"),
        ("gulpfile.", "gulp"),
        ("gruntfile.", "grunt"),
        ("svgo.config.", "svgo"),
        ("electron-builder.", "electron"),
        ("capacitor.config.", "capacitor"),
        ("ionic.config.", "ionic"),
        ("tauri.conf.", "tauri"),
        ("prisma.", "prisma"),
        ("storybook.", "storybook"),
        ("requirements", "python"),
        ("tsconfig.", "typescript"),
        ("docker-compose.", "docker"),
        ("compose.", "docker"),
        ("dockerfile.", "docker"),
        ("dockerfile-", "docker"),
        (".env", ""),
        ("hypr", "hyprland"),
        ("cmakelists", "cmake"),
        ("jenkinsfile", "jenkins"),
        ("vagrantfile", "vagrant"),
        ("makefile", ""),
        (".zsh", "zsh"),
        (".bash", "bash"),
    ];
    for (stem, d) in STEMS {
        if n.starts_with(stem) {
            let yaml = n.ends_with(".yml") || n.ends_with(".yaml");
            let skip = match *stem {
                "hypr" => !(n.ends_with(".conf") || n.ends_with(".lua")),
                "compose." | "docker-compose." => !yaml,
                "requirements" => !(n.ends_with(".txt") || n.ends_with(".in")),
                _ => false,
            };
            if skip {
                continue;
            }
            return (!d.is_empty()).then_some(*d);
        }
    }
    const TAILS: &[(&str, &str)] = &[
        (".pkg.tar.zst", "archlinux"),
        (".pkg.tar.xz", "archlinux"),
        (".pkg.tar.gz", "archlinux"),
        (".blade.php", "laravel"),
        (".d.ts", "typescript"),
        (".service", ""),
    ];
    TAILS.iter().find(|(t, _)| n.ends_with(t)).and_then(|(_, d)| (!d.is_empty()).then_some(*d))
}

fn by_ext(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "py" | "pyw" | "pyi" | "pyx" | "pxd" | "pyc" | "pyo" | "pyd" | "pyz" => "python",
        "ipynb" => "jupyter",
        "js" | "mjs" | "cjs" => "javascript",
        "ts" | "mts" | "cts" => "typescript",
        "jsx" | "tsx" => "react",
        "rs" | "rlib" => "rust",
        "go" => "go",
        "c" | "h" => "c",
        "cc" | "cpp" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "h++" | "ipp" | "tpp" | "inl" | "ixx" | "cppm" => "cplusplus",
        "cs" | "csx" => "csharp",
        "java" | "class" => "java",
        "kt" | "kts" | "ktm" => "kotlin",
        "rb" | "erb" | "gemspec" | "rake" | "ru" => "ruby",
        "php" | "phtml" | "php3" | "php4" | "php5" | "phps" => "php",
        "lua" => "lua",
        "luau" => "luau",
        "sh" | "bash" | "ksh" | "dash" | "bats" | "command" => "bash",
        "zsh" | "zsh-theme" => "zsh",
        "fish" => "fish",
        "ps1" | "psm1" | "psd1" | "ps1xml" => "powershell",
        "bat" | "cmd" => "msdos",
        "swift" => "swift",
        "dart" => "dart",
        "scala" | "sc" | "sbt" => "scala",
        "hs" | "lhs" | "cabal" => "haskell",
        "ex" | "exs" | "heex" | "leex" | "eex" => "elixir",
        "erl" | "hrl" => "erlang",
        "clj" | "cljc" | "edn" => "clojure",
        "cljs" => "clojurescript",
        "nim" | "nims" | "nimble" => "nim",
        "zig" | "zon" => "zig",
        "vue" => "vuejs",
        "svelte" => "svelte",
        "astro" => "astro",
        "qml" | "qrc" | "ui" | "pro" => "qt",
        "pl" | "pm" | "pod" | "t" => "perl",
        "r" | "rds" | "rdata" => "r",
        "rmd" | "rproj" => "rstudio",
        "jl" => "julia",
        "ml" | "mli" | "mll" | "mly" => "ocaml",
        "fs" | "fsi" | "fsx" | "fsproj" => "fsharp",
        "elm" => "elm",
        "cr" => "crystal",
        "sv" | "svh" => "systemverilog",
        "vh" | "verilog" => "verilog",
        "groovy" | "gvy" | "gy" | "gsh" => "groovy",
        "gradle" => "gradle",
        "m" | "mm" => "objectivec",
        "asm" | "nasm" => "nasm",
        "f" | "for" | "f77" | "f90" | "f95" | "f03" | "f08" => "fortran",
        "cob" | "cbl" | "cpy" => "cobol",
        "pas" | "dpr" | "dpk" | "lpr" | "dfm" => "delphi",
        "vb" | "vbs" | "vba" | "vbproj" => "visualbasic",
        "hx" | "hxml" => "haxe",
        "coffee" | "litcoffee" => "coffeescript",
        "purs" => "purescript",
        "rkt" | "rktl" | "scrbl" => "racket",
        "sol" => "solidity",
        "vy" => "vyper",
        "gleam" => "gleam",
        "odin" => "odin",
        "apl" | "dyalog" => "apl",
        "awk" | "gawk" => "awk",
        "plg" => "prolog",
        "vala" | "vapi" => "vala",
        "rpy" => "renpy",
        "gd" | "tscn" | "tres" | "godot" | "gdshader" => "godot",
        "mat" => "matlab",
        "wl" | "nb" => "wolfram",
        "tex" | "sty" | "cls" | "bib" | "dtx" | "ins" | "bbx" | "cbx" => "latex",
        "rexx" => "rexx",
        "ada" | "adb" | "ads" => return None,
        "html" | "htm" | "xhtml" | "shtml" => "html5",
        "css" => "css3",
        "scss" | "sass" => "sass",
        "styl" => "stylus",
        "pug" | "jade" => "pug",
        "hbs" | "handlebars" | "mustache" => "handlebars",
        "twig" => "symfony",
        "liquid" => "jekyll",
        "wasm" | "wat" => "wasm",
        "graphql" | "gql" | "graphqls" => "graphql",
        "proto" => "grpc",
        "prisma" => "prisma",
        "json" | "jsonc" | "json5" | "jsonl" | "ndjson" | "geojson" | "webmanifest" => "json",
        "yaml" | "yml" => "yaml",
        "toml" => "toml",
        "xml" | "xsd" | "xsl" | "xslt" | "plist" | "rss" | "atom" | "xaml" | "csproj" | "props" | "targets"
        | "resx" => match ext {
            "plist" => "apple",
            "csproj" | "props" | "targets" | "resx" => "dot-net",
            "xaml" => "xamarin",
            _ => "xml",
        },
        "md" | "markdown" | "mdx" | "mdown" | "mkd" => "markdown",
        "norg" => "norg",
        "sql" | "mysql" => "mysql",
        "psql" | "pgsql" => "postgresql",
        "sqlite" | "sqlite3" | "db" | "db3" | "s3db" => "sqlite",
        "duckdb" => "duckdb",
        "rdb" => "redis",
        "tf" | "tfvars" | "tfstate" | "hcl" => "terraform",
        "nix" => "nixos",
        "cmake" => "cmake",
        "bazel" | "bzl" => "bazel",
        "dockerfile" | "containerfile" => "docker",
        "vim" | "vimrc" => "vim",
        "el" | "elc" => "emacs",
        "sln" | "suo" | "vcxproj" | "natvis" => "visualstudio",
        "nupkg" | "nuspec" => "nuget",
        "xcodeproj" | "xcworkspace" | "storyboard" | "xib" | "pbxproj" => "xcode",
        "glsl" | "vert" | "frag" | "geom" | "tesc" | "tese" | "comp" => "opengl",
        "wgsl" => "webgpu",
        "spv" => "vulkan",
        "ino" | "pde" => "arduino",
        "unity" | "prefab" | "unitypackage" => "unity",
        "uproject" | "uasset" | "umap" | "uplugin" => "unrealengine",
        "love" => "love2d",
        "pub" => "ssh",
        "conf" => return None,
        "pt" | "pth" | "ckpt" => "pytorch",
        "keras" | "h5" => "keras",
        "tflite" => "tensorflow",
        "npy" | "npz" => "numpy",
        "pkl" | "pickle" | "whl" | "egg" => "python",
        "safetensors" | "gguf" => "huggingface",
        "onnx" => return None,
        "psd" | "psb" => "photoshop",
        "ai" | "eps" => "illustrator",
        "xd" => "xd",
        "fig" => "figma",
        "sketch" => "sketch",
        "xcf" => "gimp",
        "kra" => return None,
        "aep" | "aet" => "aftereffects",
        "prproj" => "premierepro",
        "blend" | "blend1" => "blender",
        "ma" | "mb" => "maya",
        "max" => "threedsmax",
        "drawio" => return None,
        "deb" => "debian",
        "rpm" => "redhat",
        "apk" | "aab" | "aar" => "android",
        "dmg" | "pkg" | "ipa" | "app" => "apple",
        "exe" | "msi" | "msix" | "dll" => "windows11",
        "appimage" => "linux",
        "jar" | "war" | "ear" => "java",
        "gem" => "ruby",
        "crate" => "rust",
        _ => return None,
    })
}

#[repr(C)]
struct RsvgRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

struct Rsvg {
    _lib: libloading::Library,
    new_from_data: unsafe extern "C" fn(*const u8, usize, *mut *mut glib::ffi::GError) -> *mut c_void,
    render: unsafe extern "C" fn(*mut c_void, *mut cairo::ffi::cairo_t, *const RsvgRect, *mut *mut glib::ffi::GError) -> glib::ffi::gboolean,
}

fn rsvg() -> Option<&'static Rsvg> {
    thread_local! {
        static LIB: Option<&'static Rsvg> = unsafe {
            (|| {
                let lib = libloading::Library::new("librsvg-2.so.2").ok()?;
                let new_from_data = *lib.get(b"rsvg_handle_new_from_data\0").ok()?;
                let render = *lib.get(b"rsvg_handle_render_document\0").ok()?;
                Some(&*Box::leak(Box::new(Rsvg { _lib: lib, new_from_data, render })))
            })()
        };
    }
    LIB.with(|l| *l)
}

fn render(svg: &[u8], px: i32, tint: Option<Col>) -> Option<cairo::ImageSurface> {
    let r = rsvg()?;
    let surf = cairo::ImageSurface::create(cairo::Format::ARgb32, px, px).ok()?;
    {
        let cr = Context::new(&surf).ok()?;
        unsafe {
            let h = (r.new_from_data)(svg.as_ptr(), svg.len(), std::ptr::null_mut());
            if h.is_null() {
                return None;
            }
            let vp = RsvgRect { x: 0.0, y: 0.0, w: px as f64, h: px as f64 };
            let ok = (r.render)(h, cr.to_raw_none(), &vp, std::ptr::null_mut());
            glib::gobject_ffi::g_object_unref(h as *mut _);
            if ok == 0 {
                return None;
            }
        }
        if let Some(c) = tint {
            cr.set_operator(cairo::Operator::In);
            setc(&cr, c, 1.0);
            let _ = cr.paint();
        }
    }
    surf.flush();
    Some(surf)
}

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
enum Look {
    Paper,
    Glass,
}

thread_local! {
    static CACHE: RefCell<HashMap<(&'static str, i32, Look), Option<cairo::ImageSurface>>> = RefCell::new(HashMap::new());
}

fn glow(brand: Col) -> Col {
    let (r, g, b) = brand.rgb();
    if r.max(g).max(b) - r.min(g).min(b) < 0.12 {
        return T2;
    }
    let mut c = brand;
    for _ in 0..12 {
        if c.luma() >= 0.52 {
            break;
        }
        c = c.mix(WHITE, 0.18);
    }
    if c.luma() < 0.52 { T1 } else { c }
}

fn surface(l: &'static Logo, px: i32, look: Look) -> Option<cairo::ImageSurface> {
    let px = px.clamp(8, 512);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(s) = c.get(&(l.name, px, look)) {
            return s.clone();
        }
        if c.len() > 600 {
            c.clear();
        }
        let s = match (look, l.mono) {
            (Look::Glass, Some(m)) => render(m, px, Some(glow(l.brand))),
            _ => render(l.svg, px, None),
        };
        c.insert((l.name, px, look), s.clone());
        crate::trim_soon();
        s
    })
}

fn device_scale(cr: &Context) -> f64 {
    cr.target().device_scale().0.max(1.0)
}

fn blit(cr: &Context, l: &'static Logo, x: f64, y: f64, s: f64, look: Look, a: f64) -> bool {
    let k = device_scale(cr);
    let px = (s * k).round() as i32;
    let Some(sf) = surface(l, px, look) else { return false };
    let _ = cr.save();
    cr.translate(x, y);
    cr.scale(s / px as f64, s / px as f64);
    let _ = cr.set_source_surface(&sf, 0.0, 0.0);
    paint_a(cr, a);
    let _ = cr.restore();
    true
}

pub fn file_icon(pt: &Pt, e: &Entry, x: f64, y: f64, s: f64, a: f64) -> bool {
    let Some(l) = for_file(&e.name, &e.ext).and_then(logo) else { return false };
    if s < 28.0 {
        let m = s * 0.06;
        return blit(pt.cr, l, x + m, y + m, s - 2.0 * m, Look::Glass, a);
    }
    paper(pt, l, x, y, s, (!e.ext.is_empty() && s >= 56.0).then(|| e.ext.to_uppercase().chars().take(4).collect::<String>()).as_deref(), a)
}

fn paper(pt: &Pt, l: &'static Logo, x: f64, y: f64, s: f64, label: Option<&str>, a: f64) -> bool {
    let cr = pt.cr;
    let lg = s * if label.is_some() { 0.40 } else { 0.46 };
    let k = device_scale(cr);
    if surface(l, (lg * k).round() as i32, Look::Paper).is_none() {
        return false;
    }
    let (w, h) = (s * 0.76, s * 0.94);
    let (px, py) = (x + (s - w) / 2.0, y + (s - h) / 2.0);
    let f = w * 0.30;
    let r = (s * 0.06).max(1.0);
    let _ = cr.save();
    if a < 1.0 {
        cr.push_group();
    }
    let sheet = |cr: &Context| {
        cr.new_path();
        cr.move_to(px + r, py);
        cr.line_to(px + w - f, py);
        cr.line_to(px + w, py + f);
        cr.line_to(px + w, py + h - r);
        cr.arc(px + w - r, py + h - r, r, 0.0, 0.5 * PI);
        cr.line_to(px + r, py + h);
        cr.arc(px + r, py + h - r, r, 0.5 * PI, PI);
        cr.line_to(px, py + r);
        cr.arc(px + r, py + r, r, PI, 1.5 * PI);
        cr.close_path();
    };
    cr.translate(0.0, s * 0.012);
    sheet(cr);
    setc(cr, CRUST, 0.30);
    fill(cr);
    cr.translate(0.0, -s * 0.012);
    sheet(cr);
    let g = cairo::LinearGradient::new(0.0, py, 0.0, py + h);
    let top = PAPER.mix(l.brand, 0.04).rgb();
    let bot = PAPER.mix(l.brand, 0.12).mix(CRUST, 0.04).rgb();
    g.add_color_stop_rgb(0.0, top.0, top.1, top.2);
    g.add_color_stop_rgb(1.0, bot.0, bot.1, bot.2);
    let _ = cr.set_source(&g);
    fill(cr);
    cr.move_to(px + w - f, py);
    cr.line_to(px + w - f, py + f - r * 0.4);
    cr.arc_negative(px + w - f + r * 0.4, py + f - r * 0.4, r * 0.4, PI, 0.5 * PI);
    cr.line_to(px + w, py + f);
    cr.close_path();
    setc(cr, l.brand.mix(WHITE, 0.10), 1.0);
    fill(cr);
    if label.is_some() {
        let bh = s * 0.20;
        cr.save().ok();
        sheet(cr);
        cr.clip();
        cr.rectangle(px, py + h - bh, w, bh);
        setc(cr, l.brand, 1.0);
        fill(cr);
        cr.restore().ok();
    }
    let ly = if label.is_some() { py + (h - s * 0.20 - lg) * 0.56 } else { py + (h - lg) / 2.0 + f * 0.12 };
    blit(cr, l, px + (w - lg) / 2.0, ly, lg, Look::Paper, 1.0);
    if let Some(lb) = label {
        let ink = if l.brand.luma() > 0.55 { CRUST } else { WHITE };
        pt.text(px + w / 2.0, py + h - s * 0.20, lb).col(ink).px(s * 0.115).wt(700).center().vbox(s * 0.20).flat().maxw(w - 4.0).go();
    }
    if a < 1.0 {
        let _ = cr.pop_group_to_source();
        paint_a(cr, a);
    }
    let _ = cr.restore();
    true
}

pub fn folder_badge(pt: &Pt, name: &str, x: f64, y: f64, s: f64, a: f64) {
    let Some(l) = for_dir(name).and_then(logo) else { return };
    let cr = pt.cr;
    if s >= 30.0 {
        let d = s * 0.40;
        let (cx, cy) = (x + s / 2.0, y + s * 0.62);
        cr.new_path();
        cr.arc(cx, cy + s * 0.012, d / 2.0, 0.0, 2.0 * PI);
        setc(cr, FOLDER_EMB, 0.35 * a);
        fill(cr);
        cr.arc(cx, cy, d / 2.0, 0.0, 2.0 * PI);
        setc(cr, PAPER, 0.96 * a);
        fill(cr);
        let lg = d * 0.66;
        blit(cr, l, cx - lg / 2.0, cy - lg / 2.0, lg, Look::Paper, a);
    } else {
        let b = (s * 0.62).max(9.0);
        let (bx, by) = (x + s - b * 0.82, y + s - b * 0.78);
        rrect(cr, bx - 1.0, by - 1.0, b + 2.0, b + 2.0, (b + 2.0) * 0.30);
        setc(cr, BASE, 0.92 * a);
        fill(cr);
        blit(cr, l, bx + b * 0.08, by + b * 0.08, b * 0.84, Look::Glass, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logos_sorted_and_present() {
        let names: Vec<_> = data::LOGOS.iter().map(|l| l.name).collect();
        let mut sorted = names.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(names, sorted, "icon_data.rs must be sorted and unique");
        for l in data::LOGOS {
            assert!(l.svg.starts_with(b"<svg") || l.svg.windows(4).any(|w| w == b"<svg"), "{} is not an svg", l.name);
        }
    }

    #[test]
    fn picks() {
        let f = |n: &str| {
            let ext = n.rfind('.').filter(|&i| i > 0).map(|i| n[i + 1..].to_lowercase()).unwrap_or_default();
            for_file(n, &ext)
        };
        assert_eq!(f("main.rs"), Some("rust"));
        assert_eq!(f("Cargo.toml"), Some("rust"));
        assert_eq!(f("script.PY"), Some("python"));
        assert_eq!(f("Dockerfile"), Some("docker"));
        assert_eq!(f("docker-compose.prod.yml"), Some("docker"));
        assert_eq!(f(".gitignore"), Some("git"));
        assert_eq!(f("vite.config.ts"), Some("vitejs"));
        assert_eq!(f("hyprland.conf"), Some("hyprland"));
        assert_eq!(f("hyprland.lua"), Some("hyprland"));
        assert_eq!(f("hyperfine.conf"), None);
        assert_eq!(f("infinity-file-manager-2.0.0-1-x86_64.pkg.tar.zst"), Some("archlinux"));
        assert_eq!(f("index.d.ts"), Some("typescript"));
        assert_eq!(f(".env.local"), None);
        assert_eq!(f("Makefile"), None);
        assert_eq!(f("notes.txt"), None);
        assert_eq!(f("photo.jpg"), None);
        assert_eq!(for_dir(".git"), Some("git"));
        assert_eq!(for_dir("node_modules"), Some("nodejs"));
        assert_eq!(for_dir("Documents"), None);
    }

    #[test]
    fn every_target_bundled() {
        let src = include_str!("iconic.rs");
        let re = regex::Regex::new(r#"(?:=>|,)\s*"([a-z0-9-]+)"\s*[,)]"#).unwrap();
        let mut missing = Vec::new();
        for c in re.captures_iter(src) {
            let n = &c[1];
            if logo(n).is_none() {
                missing.push(n.to_string());
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "not bundled: {missing:?}");
    }
}
