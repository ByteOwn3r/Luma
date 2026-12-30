//! Built-in palettes shared by the desktop and iOS clients.
pub struct BuiltinPalette {
    pub id: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub colors: [u32; 19],
}

pub const BUILTINS: &[BuiltinPalette] = &[
    BuiltinPalette {
        id: "gruvbox-dark",
        name: "Gruvbox Dark",
        dark: true,
        colors: [
            0x1d2021, 0x282828, 0x3c3836, 0x504945, 0x665c54, 0x7c6f64, 0xfbf1c7, 0xebdbb2,
            0xd5c4a1, 0xbdae93, 0xa89984, 0x928374, 0xfb4934, 0xb8bb26, 0xfabd2f, 0x83a598,
            0xd3869b, 0x8ec07c, 0xfe8019,
        ],
    },
    BuiltinPalette {
        id: "gruvbox-light",
        name: "Gruvbox Light",
        dark: false,
        colors: [
            0xf2e5bc, 0xfbf1c7, 0xebdbb2, 0xd5c4a1, 0xbdae93, 0xa89984, 0x282828, 0x3c3836,
            0x504945, 0x665c54, 0x7c6f64, 0x928374, 0x9d0006, 0x79740e, 0xb57614, 0x076678,
            0x8f3f71, 0x427b58, 0xaf3a03,
        ],
    },
    BuiltinPalette {
        id: "nord",
        name: "Nord",
        dark: true,
        colors: [
            0x272c36, 0x2e3440, 0x3b4252, 0x434c5e, 0x4c566a, 0x616e88, 0xeceff4, 0xe5e9f0,
            0xd8dee9, 0xc2c9d6, 0xa3adbf, 0x7b869c, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1,
            0xb48ead, 0x8fbcbb, 0xd08770,
        ],
    },
    BuiltinPalette {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        dark: true,
        colors: [
            0x181825, 0x1e1e2e, 0x313244, 0x45475a, 0x585b70, 0x6c7086, 0xf5f7ff, 0xcdd6f4,
            0xbac2de, 0xa6adc8, 0x9399b2, 0x7f849c, 0xf38ba8, 0xa6e3a1, 0xf9e2af, 0x89b4fa,
            0xcba6f7, 0x94e2d5, 0xfab387,
        ],
    },
    BuiltinPalette {
        id: "tokyo-night",
        name: "Tokyo Night",
        dark: true,
        colors: [
            0x16161e, 0x1a1b26, 0x24283b, 0x2f3549, 0x414868, 0x565f89, 0xe0e6ff, 0xc0caf5,
            0xa9b1d6, 0x9aa5ce, 0x787c99, 0x636a8c, 0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7,
            0xbb9af7, 0x73daca, 0xff9e64,
        ],
    },
    BuiltinPalette {
        id: "one-dark-pro",
        name: "One Dark Pro",
        dark: true,
        colors: [
            0x21252b, 0x282c34, 0x2c313a, 0x3e4451, 0x4b5263, 0x5c6370, 0xffffff, 0xabb2bf,
            0x9da5b4, 0x8b929e, 0x7f848e, 0x5c6370, 0xe06c75, 0x98c379, 0xe5c07b, 0x61afef,
            0xc678dd, 0x56b6c2, 0xd19a66,
        ],
    },
    BuiltinPalette {
        id: "dracula",
        name: "Dracula Official",
        dark: true,
        colors: [
            0x21222c, 0x282a36, 0x343746, 0x44475a, 0x565a70, 0x6272a4, 0xffffff, 0xf8f8f2,
            0xe2e2dc, 0xc0c3d6, 0x9ea3c0, 0x6272a4, 0xff5555, 0x50fa7b, 0xf1fa8c, 0x8be9fd,
            0xbd93f9, 0x8be9fd, 0xffb86c,
        ],
    },
    BuiltinPalette {
        id: "github-dark",
        name: "GitHub Dark",
        dark: true,
        colors: [
            0x010409, 0x0d1117, 0x161b22, 0x21262d, 0x30363d, 0x6e7681, 0xf0f6fc, 0xe6edf3,
            0xc9d1d9, 0xb1bac4, 0x8b949e, 0x6e7681, 0xff7b72, 0x7ee787, 0xd29922, 0x58a6ff,
            0xd2a8ff, 0x76e3ea, 0xffa657,
        ],
    },
    BuiltinPalette {
        id: "github-light",
        name: "GitHub Light",
        dark: false,
        colors: [
            0xf6f8fa, 0xffffff, 0xeaeef2, 0xd8dee4, 0xd0d7de, 0x8c959f, 0x010409, 0x1f2328,
            0x32383f, 0x424a53, 0x59636e, 0x6e7781, 0xcf222e, 0x116329, 0x9a6700, 0x0969da,
            0x8250df, 0x1b7c83, 0xbc4c00,
        ],
    },
];
