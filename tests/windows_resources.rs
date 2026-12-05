//! The resources the build script gives a Windows executable, read back out of
//! the object it writes for the linker. The object is made the same way on
//! every machine, so these tests run wherever the others do, though no required
//! check builds for Windows: they read it as a linker does, by its relocations,
//! and then as Windows does, from the root of the resources' directory down.
//! One also has the writer make the object for a copy of the icon cut down to
//! two images, and compares that byte for byte with what LLVM's resource
//! compiler and converter make of a resource script giving the same resources
//! (`tests/fixtures/windows_resources/README.md`). The game's own object is not
//! compared with LLVM's here.
//!
//! What they cannot show is a linker taking the object, or Windows showing
//! what it holds. `docs/TESTING.md`, "Icon tests", says how that was seen.

#[path = "../build/windows_resources.rs"]
mod windows_resources;

use std::collections::BTreeMap;

use windows_resources::{Description, Machine, Version, copyright_line};

/// The icon the build script reads.
const ICON: &[u8] = include_bytes!("../icons/go-together.ico");

const DESCRIPTION: Description = Description {
    name: "Go Together",
    executable: "go-together",
    copyright: "Copyright (c) 2026 SKutai",
};

/// The icon the fixtures' resource scripts name: the game's icon cut down
/// to its first two images, so that the objects made from it stay small
/// and stay the same when the game's icon is drawn again.
const FIXTURE_ICON: &[u8] = include_bytes!("fixtures/windows_resources/two-images.ico");

/// The description the fixtures' resource scripts give. It is kept apart
/// from [`DESCRIPTION`], which follows `LICENSE`, so that a change to the
/// license's copyright line does not mean making the fixtures again.
const FIXTURE_DESCRIPTION: Description = Description {
    name: "Go Together",
    executable: "go-together",
    copyright: "Copyright (c) 2026 SKutai",
};

/// What LLVM's `llvm-rc` and `llvm-cvtres` made of the fixtures' resource
/// scripts, for each machine and for a pre-release.
const MADE_BY_LLVM: [(&str, &str, &[u8]); 4] = [
    (
        "x86_64",
        "1.0.0",
        include_bytes!("fixtures/windows_resources/x86_64.obj"),
    ),
    (
        "x86_64",
        "1.0.0-rc.1",
        include_bytes!("fixtures/windows_resources/x86_64-pre-release.obj"),
    ),
    (
        "aarch64",
        "1.0.0",
        include_bytes!("fixtures/windows_resources/aarch64.obj"),
    ),
    (
        "x86",
        "1.0.0",
        include_bytes!("fixtures/windows_resources/x86.obj"),
    ),
];

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
const ENGLISH_UNITED_STATES: u16 = 0x0409;

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// The object for `arch` and `version`, with the game's icon and description.
fn object_for(arch: &str, version: &str) -> Vec<u8> {
    object_with(arch, version, ICON, &DESCRIPTION)
}

/// The object for `arch` and `version`, with `icon` and `description`.
fn object_with(arch: &str, version: &str, icon: &[u8], description: &Description) -> Vec<u8> {
    let machine = Machine::of(arch).expect("a machine the build knows");
    let version = Version::parse(version).expect("a version the build takes");
    windows_resources::object(&machine, icon, &version, description).expect("an object")
}

/// What an object holds, as a linker and then Windows read it.
struct Read {
    /// The file header's machine.
    machine: u16,
    /// The value of the `@feat.00` symbol.
    features: u32,
    /// The type of every relocation, which is the machine's.
    relocation_types: Vec<u16>,
    /// Each resource by type, ID and language, in the order the directory
    /// lists them.
    resources: Vec<((u16, u16, u16), Vec<u8>)>,
}

impl Read {
    fn resource(&self, kind: u16, id: u16) -> &[u8] {
        let (_, bytes) = self
            .resources
            .iter()
            .find(|((k, i, _), _)| (*k, *i) == (kind, id))
            .unwrap_or_else(|| panic!("no resource of type {kind} and ID {id}"));
        bytes
    }

    fn ids_of(&self, kind: u16) -> Vec<u16> {
        self.resources
            .iter()
            .filter(|((k, _, _), _)| *k == kind)
            .map(|((_, id, _), _)| *id)
            .collect()
    }
}

/// Reads `object`. A data entry gives its resource's place as an address
/// that the linker writes from a relocation: here, the value of the symbol
/// the relocation names, which lies in the data section, plus what the
/// field already holds. Each resource starts on an eight-byte boundary of
/// the data, which is where `llvm-cvtres` puts it, and the first symbol is
/// `@feat.00`, a value rather than a place in a section.
fn read(object: &[u8]) -> Read {
    assert_eq!(u16_at(object, 2), 2, "two sections");
    assert_eq!(u32_at(object, 4), 0, "no time stamp");
    let symbols_at = u32_at(object, 8) as usize;
    assert_eq!(&object[symbols_at..symbols_at + 8], b"@feat.00");
    assert_eq!(
        u16_at(object, symbols_at + 12),
        0xffff,
        "@feat.00 is IMAGE_SYM_ABSOLUTE"
    );
    let section = |number: usize| {
        let header = 20 + 40 * number;
        let size = u32_at(object, header + 16) as usize;
        let at = u32_at(object, header + 20) as usize;
        (
            &object[header..header + 8],
            &object[at..at + size],
            u32_at(object, header + 24) as usize,
            usize::from(u16_at(object, header + 32)),
        )
    };
    let (name, directory, relocations_at, relocations) = section(0);
    assert_eq!(name, b".rsrc$01");
    let (name, data, _, data_relocations) = section(1);
    assert_eq!(name, b".rsrc$02");
    assert_eq!(data_relocations, 0, "the data needs no relocation");

    let mut places = BTreeMap::new();
    let mut relocation_types = Vec::new();
    for relocation in 0..relocations {
        let at = relocations_at + 10 * relocation;
        let field = u32_at(object, at) as usize;
        let symbol = symbols_at + 18 * u32_at(object, at + 4) as usize;
        relocation_types.push(u16_at(object, at + 8));
        assert_eq!(
            u16_at(object, symbol + 12),
            2,
            "a symbol in the data section"
        );
        let place = u32_at(object, symbol + 8) + u32_at(directory, field);
        places.insert(field, place as usize);
    }

    let mut resources = Vec::new();
    for (kind, id_table) in table(directory, 0) {
        let id_table = id_table.expect("a type leads to a table of IDs");
        for (id, language_table) in table(directory, id_table) {
            let language_table = language_table.expect("an ID leads to a table of languages");
            for (language, data_entry) in table(directory, language_table) {
                assert!(data_entry.is_none(), "a language leads to a data entry");
                let entry = u32_at(directory, language_table + 20) as usize;
                let start = places[&entry];
                assert_eq!(start % 8, 0, "resource {kind} {id} is aligned");
                let length = u32_at(directory, entry + 4) as usize;
                resources.push(((kind, id, language), data[start..start + length].to_vec()));
            }
        }
    }
    assert_eq!(
        places.len(),
        resources.len(),
        "a relocation for each resource and no more"
    );
    Read {
        machine: u16_at(object, 0),
        features: u32_at(object, symbols_at + 8),
        relocation_types,
        resources,
    }
}

/// The entries of the directory's table at `at`, each an ID and the table it
/// leads to, or `None` where it leads to a data entry. They are listed by ID
/// alone, none by name, in ascending order, which is the order the loader
/// searches them in.
fn table(directory: &[u8], at: usize) -> Vec<(u16, Option<usize>)> {
    assert_eq!(u16_at(directory, at + 12), 0, "no entry by name");
    let entries: Vec<(u16, Option<usize>)> = (0..usize::from(u16_at(directory, at + 14)))
        .map(|index| {
            let entry = at + 16 + 8 * index;
            let id = u32_at(directory, entry);
            let offset = u32_at(directory, entry + 4);
            let id = u16::try_from(id).expect("an ID, not a name");
            let leads_to = (offset & 0x8000_0000 != 0).then_some((offset & 0x7fff_ffff) as usize);
            (id, leads_to)
        })
        .collect();
    assert!(
        entries.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "the entries at {at} ascend"
    );
    entries
}

/// The images of the `.ico`, read independently of the build script: each
/// entry of its directory, and the bytes it points at.
fn ico_images() -> Vec<(&'static [u8], &'static [u8])> {
    (0..usize::from(u16_at(ICON, 4)))
        .map(|index| {
            let entry = &ICON[6 + 16 * index..6 + 16 * (index + 1)];
            let length = u32_at(entry, 8) as usize;
            let start = u32_at(entry, 12) as usize;
            (entry, &ICON[start..start + length])
        })
        .collect()
}

/// A block of version information.
struct Block<'a> {
    key: String,
    value: &'a [u8],
    is_text: bool,
    children: Vec<Block<'a>>,
}

impl Block<'_> {
    fn child(&self, key: &str) -> &Self {
        self.children
            .iter()
            .find(|child| child.key == key)
            .unwrap_or_else(|| panic!("{} has no block {key}", self.key))
    }

    fn text(&self) -> String {
        assert!(self.is_text, "{} holds text", self.key);
        let units: Vec<u16> = self.value.chunks(2).map(|unit| u16_at(unit, 0)).collect();
        let (last, text) = units.split_last().expect("a terminating zero");
        assert_eq!(*last, 0, "{}'s value ends with a zero", self.key);
        String::from_utf16(text).expect("UTF-16")
    }
}

/// Reads the block that `bytes` begins with, which ends where its length
/// says. Its key and its value start on four-byte boundaries, as each child
/// does; a value of text is measured in UTF-16 units. The length takes in
/// the padding before each child and none after the block's last byte, as
/// `VS_VERSIONINFO`'s documentation says.
fn block(bytes: &[u8]) -> Block<'_> {
    let length = usize::from(u16_at(bytes, 0));
    let value_length = usize::from(u16_at(bytes, 2));
    let is_text = match u16_at(bytes, 4) {
        0 => false,
        1 => true,
        other => panic!("a block's type is 0 or 1, not {other}"),
    };
    let mut at = 6;
    let mut key = Vec::new();
    while u16_at(bytes, at) != 0 {
        key.push(u16_at(bytes, at));
        at += 2;
    }
    let key = String::from_utf16(&key).expect("a UTF-16 key");
    at = (at + 2).next_multiple_of(4);
    let value_bytes = if is_text {
        2 * value_length
    } else {
        value_length
    };
    let value = &bytes[at..at + value_bytes];
    at += value_bytes;
    let mut children = Vec::new();
    while at < length {
        at = at.next_multiple_of(4);
        assert!(at < length, "{key}'s length takes in padding after it");
        let child = block(&bytes[at..length]);
        at += usize::from(u16_at(&bytes[at..], 0));
        children.push(child);
    }
    assert_eq!(at, length, "{key} ends where its length says");
    Block {
        key,
        value,
        is_text,
        children,
    }
}

/// The version information of `object`, and in it the fields of
/// `VS_FIXEDFILEINFO`, one number each.
fn version_information(object: &[u8]) -> (Vec<u8>, Vec<u32>) {
    let bytes = read(object).resource(RT_VERSION, 1).to_vec();
    let root = block(&bytes);
    assert_eq!(root.key, "VS_VERSION_INFO");
    assert!(!root.is_text);
    let fixed = root.value.chunks(4).map(|field| u32_at(field, 0)).collect();
    (bytes, fixed)
}

/// The strings of the version information of `object`, by key.
fn strings(bytes: &[u8]) -> BTreeMap<String, String> {
    let root = block(bytes);
    root.child("StringFileInfo")
        .child("040904B0")
        .children
        .iter()
        .map(|string| (string.key.clone(), string.text()))
        .collect()
}

#[test]
fn the_object_is_byte_for_byte_what_llvms_tools_make_of_a_resource_script() {
    for (arch, version, made_by_llvm) in MADE_BY_LLVM {
        let object = object_with(arch, version, FIXTURE_ICON, &FIXTURE_DESCRIPTION);
        let first_difference = (0..object.len().max(made_by_llvm.len()))
            .find(|&at| object.get(at) != made_by_llvm.get(at));
        assert_eq!(
            first_difference,
            None,
            "{arch}, {version}: {} bytes written, {} made by LLVM's tools \
             (tests/fixtures/windows_resources/README.md)",
            object.len(),
            made_by_llvm.len()
        );
    }
}

#[test]
fn every_image_of_the_ico_is_an_icon_resource_in_the_files_order() {
    let read = read(&object_for("x86_64", "1.0.0"));
    let images = ico_images();
    assert_eq!(images.len(), 8, "the .ico holds eight images");
    assert_eq!(read.ids_of(RT_ICON), (1..=8).collect::<Vec<u16>>());
    for (index, (_, image)) in images.iter().enumerate() {
        let id = u16::try_from(index + 1).unwrap();
        assert_eq!(read.resource(RT_ICON, id), *image, "image {index}");
    }
    assert!(
        read.resources
            .iter()
            .all(|((_, _, language), _)| *language == ENGLISH_UNITED_STATES),
        "every resource is filed under English (United States)"
    );
}

#[test]
fn the_group_lists_each_image_as_the_ico_does_with_its_resource_id() {
    let read = read(&object_for("x86_64", "1.0.0"));
    assert_eq!(read.ids_of(RT_GROUP_ICON), [1]);
    let group = read.resource(RT_GROUP_ICON, 1);
    let images = ico_images();
    assert_eq!(group[..4], [0, 0, 1, 0], "an icon's group, not a cursor's");
    assert_eq!(usize::from(u16_at(group, 4)), images.len());
    assert_eq!(group.len(), 6 + 14 * images.len());
    for (index, (entry, _)) in images.iter().enumerate() {
        let listed = &group[6 + 14 * index..6 + 14 * (index + 1)];
        assert_eq!(listed[..12], entry[..12], "image {index}'s size and format");
        assert_eq!(
            usize::from(u16_at(listed, 12)),
            index + 1,
            "image {index}'s resource ID"
        );
    }
}

#[test]
fn the_version_information_gives_the_version_the_name_and_the_copyright() {
    let (bytes, fixed) = version_information(&object_for("x86_64", "1.0.0"));
    assert_eq!(fixed.len(), 13, "VS_FIXEDFILEINFO is 13 numbers");
    assert_eq!(
        fixed[..2],
        [0xfeef_04bd, 0x0001_0000],
        "its signature and version"
    );
    assert_eq!(fixed[2..4], [0x0001_0000, 0], "the file version, 1.0.0.0");
    assert_eq!(
        fixed[4..6],
        [0x0001_0000, 0],
        "the product version, 1.0.0.0"
    );
    assert_eq!(fixed[6], 0x3f, "the mask: each of the six flags is meant");
    assert_eq!(fixed[7], 0, "no flag: not a pre-release");
    assert_eq!(
        fixed[8..10],
        [0x0004_0004, 1],
        "an application for Windows NT"
    );
    let expected: BTreeMap<String, String> = [
        ("FileDescription", "Go Together"),
        ("FileVersion", "1.0.0"),
        ("InternalName", "go-together"),
        ("LegalCopyright", "Copyright (c) 2026 SKutai"),
        ("OriginalFilename", "go-together.exe"),
        ("ProductName", "Go Together"),
        ("ProductVersion", "1.0.0"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value.to_string()))
    .collect();
    assert_eq!(strings(&bytes), expected);
    let root = block(&bytes);
    let translation = root.child("VarFileInfo").child("Translation");
    assert_eq!(
        translation.value,
        [0x09, 0x04, 0xb0, 0x04],
        "English (United States), in UTF-16, as the table's key 040904B0 says"
    );
}

#[test]
fn a_block_that_holds_only_blocks_is_marked_as_text() {
    let (bytes, _) = version_information(&object_for("x86_64", "1.0.0"));
    let root = block(&bytes);
    let string_file_info = root.child("StringFileInfo");
    let var_file_info = root.child("VarFileInfo");
    for parent in [
        string_file_info,
        string_file_info.child("040904B0"),
        var_file_info,
    ] {
        assert!(parent.value.is_empty(), "{} has no value", parent.key);
        assert!(parent.is_text, "{} is marked as text", parent.key);
    }
    assert!(!root.is_text, "VS_FIXEDFILEINFO is bytes");
    assert!(
        !var_file_info.child("Translation").is_text,
        "the translation is bytes"
    );
}

#[test]
fn a_pre_release_keeps_three_numbers_and_is_marked_as_a_pre_release() {
    for (version, numbers, pre_release) in [
        ("1.0.0-rc.1", [0x0001_0000, 0], true),
        ("1.0.0-rc.1+build.7", [0x0001_0000, 0], true),
        ("1.2.3+build-7", [0x0001_0002, 0x0003_0000], false),
        ("65535.65535.65535", [0xffff_ffff, 0xffff_0000], false),
    ] {
        let (bytes, fixed) = version_information(&object_for("x86_64", version));
        assert_eq!(fixed[2..4], numbers, "{version}'s file version");
        assert_eq!(fixed[4..6], numbers, "{version}'s product version");
        assert_eq!(fixed[7] == 0x2, pre_release, "{version}'s flags");
        let strings = strings(&bytes);
        assert_eq!(strings["FileVersion"], version);
        assert_eq!(strings["ProductVersion"], version);
    }
}

#[test]
fn a_version_the_numeric_fields_cannot_hold_stops_the_build() {
    for version in ["65536.0.0", "1.65536.0", "1.0.65536", "1.0", "1.0.0.0"] {
        assert!(Version::parse(version).is_err(), "{version}");
    }
    assert!(
        Version::parse("65535.0.0").is_ok(),
        "the largest number that fits"
    );
}

#[test]
fn each_machine_gets_its_own_header_and_relocations() {
    for (arch, machine, relocation) in [
        ("x86_64", 0x8664, 0x0003),
        ("aarch64", 0xaa64, 0x0002),
        ("x86", 0x014c, 0x0007),
    ] {
        let read = read(&object_for(arch, "1.0.0"));
        assert_eq!(read.machine, machine, "{arch}");
        assert_eq!(read.features & 1, 1, "{arch}: safe for /SAFESEH");
        assert_eq!(read.relocation_types.len(), read.resources.len(), "{arch}");
        assert!(
            read.relocation_types.iter().all(|&kind| kind == relocation),
            "{arch}"
        );
    }
    assert!(
        Machine::of("arm").is_err(),
        "a machine the build does not know"
    );
}

#[test]
fn an_icon_that_is_not_an_ico_stops_the_build() {
    let machine = Machine::of("x86_64").unwrap();
    let version = Version::parse("1.0.0").unwrap();
    let object = |icon: &[u8]| windows_resources::object(&machine, icon, &version, &DESCRIPTION);
    assert!(object(ICON).is_ok(), "the game's icon");
    assert!(object(&[]).is_err(), "nothing");
    assert!(object(&[0, 0, 2, 0, 1, 0]).is_err(), "a cursor's header");
    assert!(object(&[0, 0, 1, 0, 0, 0]).is_err(), "no image");
    let cut_short = &ICON[..ICON.len() - 1];
    assert!(object(cut_short).is_err(), "the last image cut short");
}

#[test]
fn the_copyright_line_is_the_licenses_own() {
    let license = include_str!("../LICENSE");
    let line = copyright_line(license).expect("LICENSE has a copyright line");
    assert!(license.lines().any(|written| written == line));
    assert!(line.starts_with("Copyright "));
    assert_eq!(line, DESCRIPTION.copyright, "the line these tests expect");
    assert!(copyright_line("MIT License\n\nPermission is hereby granted").is_err());
}
