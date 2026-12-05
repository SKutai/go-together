//! The resources a Windows executable of the game carries, written as the
//! object file a linker takes them in.
//!
//! Two are the game's. Its **icon** is what Explorer, the Start menu, a
//! shortcut and a pinned taskbar button show for the file: each image of
//! `icons/go-together.ico` is an icon resource of its own, and a group
//! resource lists them, from which Windows picks the image for the size it
//! draws. Its **version information** is what the Details tab of the file's
//! Properties shows: the version in fields of four numbers, and text.
//!
//! The usual way to make them is a resource script, compiled by the toolchain's
//! resource compiler: Microsoft's `rc.exe`, whose output the MSVC linker
//! converts to an object with its `cvtres`, or binutils' `windres` for the GNU
//! toolchain. [`object`] writes, from the same inputs, the kind of object such
//! a converter hands the linker: the resources' directory in a section named
//! `.rsrc$01`, the resources themselves in `.rsrc$02`, and a relocation for
//! each entry of the directory, which the linker fills in with where that
//! resource lies in the finished executable. The GNU linker takes the same
//! object. A test checks that what it writes for a copy of the icon cut down
//! to two images is byte for byte what LLVM's `llvm-rc` and `llvm-cvtres` make
//! of a resource script giving the same resources, and the game's own icon
//! gave the same bytes when compared by hand; Microsoft's own tools were not
//! compared. `docs/DISTRIBUTION.md`, "The Windows executable", says why the
//! build writes it itself, and `docs/TESTING.md`, "Icon tests", how it was
//! compared and with what.
//!
//! The formats are Microsoft's: the resource section and COFF objects in
//! its specification of the PE format, and `VS_VERSIONINFO` in the
//! documentation of the Windows API.

/// The resource types this writes, from `winuser.h`.
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;

/// The language every resource is filed under: English (United States), the
/// language of the game's text.
const LANGUAGE: u16 = 0x0409;

/// The code page the version information's text is declared in: 1200, UTF-16,
/// the encoding it is written in.
const CODE_PAGE: u16 = 1200;

/// The `Characteristics` of both sections: initialised data that is read
/// and never written or run.
const SECTION_CHARACTERISTICS: u32 = 0x4000_0040;

/// What `llvm-cvtres` writes as the file header's `Characteristics`,
/// `IMAGE_FILE_32BIT_MACHINE`, on every machine. Nothing reads it in an
/// object; it is kept so that the object is the one `llvm-cvtres` makes.
const FILE_CHARACTERISTICS: u16 = 0x0100;

/// The value of the `@feat.00` symbol, as `llvm-cvtres` writes it. Its
/// lowest bit says the object is safe for a 32-bit x86 executable linked
/// with `/SAFESEH`, which an object with no code is; without it, such a
/// link fails. Other machines do not read it.
const FEATURES: u32 = 0x11;

/// The fourth number of the file and product versions, which a version has
/// no use for here: the game has no build number.
const FOURTH_NUMBER: u32 = 0;

/// The machine an object is for: what the COFF file header calls it, and
/// the type of the relocation that writes an address relative to the start
/// of the executable, which is how a resource's data entry gives its place.
pub struct Machine {
    id: u16,
    image_relative: u16,
}

impl Machine {
    /// The machine of a target, from its `CARGO_CFG_TARGET_ARCH`.
    pub fn of(arch: &str) -> Result<Self, String> {
        let (id, image_relative) = match arch {
            // IMAGE_FILE_MACHINE_AMD64 and IMAGE_REL_AMD64_ADDR32NB.
            "x86_64" => (0x8664, 0x0003),
            // IMAGE_FILE_MACHINE_ARM64 and IMAGE_REL_ARM64_ADDR32NB.
            "aarch64" => (0xaa64, 0x0002),
            // IMAGE_FILE_MACHINE_I386 and IMAGE_REL_I386_DIR32NB.
            "x86" => (0x014c, 0x0007),
            _ => {
                return Err(format!(
                    "the Windows resources are written for x86_64, aarch64 and x86, and not \
                     yet for {arch}: build/windows_resources.rs needs its machine type and \
                     relocation"
                ));
            }
        };
        Ok(Self { id, image_relative })
    }
}

/// The package's version, as the version information states it.
pub struct Version<'a> {
    /// The version as `Cargo.toml` writes it, which the text fields hold.
    text: &'a str,
    /// Its major, minor and patch numbers, which the numeric fields hold.
    numbers: [u16; 3],
    /// Whether it is a pre-release, such as `1.0.0-rc.1`.
    pre_release: bool,
}

impl<'a> Version<'a> {
    /// Reads a version as Cargo writes one, `MAJOR.MINOR.PATCH`, perhaps
    /// with a pre-release after a `-` and build metadata after a `+`. The
    /// numeric fields hold each number in 16 bits, so a number above 65535
    /// is refused.
    pub fn parse(text: &'a str) -> Result<Self, String> {
        let without_metadata = text.split('+').next().unwrap_or(text);
        let (numbers, pre_release) = match without_metadata.split_once('-') {
            Some((numbers, _)) => (numbers, true),
            None => (without_metadata, false),
        };
        let parts: Vec<&str> = numbers.split('.').collect();
        let [major, minor, patch] = parts[..] else {
            return Err(format!(
                "the version {text} does not begin MAJOR.MINOR.PATCH, which the Windows \
                 version information needs"
            ));
        };
        let number = |part: &str| {
            part.parse::<u16>().map_err(|_| {
                format!(
                    "the version {text} has {part} for a number, and the Windows version \
                     information holds each in 16 bits, up to 65535"
                )
            })
        };
        Ok(Self {
            text,
            numbers: [number(major)?, number(minor)?, number(patch)?],
            pre_release,
        })
    }
}

/// The copyright line of the license `license`: its first line that begins
/// "Copyright", as it is written there.
pub fn copyright_line(license: &str) -> Result<&str, String> {
    license
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("Copyright"))
        .ok_or_else(|| "the license has no line that begins \"Copyright\"".to_string())
}

/// What the version information says besides the version.
pub struct Description<'a> {
    /// The game's name, given as the product's name and as the file's
    /// description, which Windows shows as the name of the running program.
    pub name: &'a str,
    /// The executable's file name without `.exe`.
    pub executable: &'a str,
    /// The copyright line, as `LICENSE` writes it.
    pub copyright: &'a str,
}

/// The object holding the executable's resources: the images of the `.ico`
/// file `icon`, a group listing them, and the version information.
pub fn object(
    machine: &Machine,
    icon: &[u8],
    version: &Version,
    description: &Description,
) -> Result<Vec<u8>, String> {
    let images = images(icon)?;
    let mut resources: Vec<Resource> = images
        .iter()
        .enumerate()
        .map(|(index, image)| Resource {
            kind: RT_ICON,
            id: image_id(index),
            bytes: image.bytes.to_vec(),
        })
        .collect();
    resources.push(Resource {
        kind: RT_GROUP_ICON,
        id: 1,
        bytes: group(&images),
    });
    resources.push(Resource {
        kind: RT_VERSION,
        id: 1,
        bytes: version_information(version, description),
    });
    Ok(coff(machine, &sections(&mut resources)))
}

/// One resource: its type, its ID among the resources of that type, and its
/// bytes.
struct Resource {
    kind: u16,
    id: u16,
    bytes: Vec<u8>,
}

/// One image of an `.ico` file: the part of its entry in the file's directory
/// that a group repeats (its size, colours, planes, bits per pixel and length),
/// and its bytes, a bitmap or a PNG.
struct Image<'a> {
    entry: &'a [u8],
    bytes: &'a [u8],
}

/// The icon resource ID of the image at `index` in the `.ico`: they are
/// numbered from 1, in the file's order.
fn image_id(index: usize) -> u16 {
    u16::try_from(index + 1).expect("an .ico holds at most 65535 images")
}

/// The images of the `.ico` file `icon`, in its order.
fn images(icon: &[u8]) -> Result<Vec<Image<'_>>, String> {
    // ICONDIR: a reserved zero, the type (1, an icon), the number of images.
    let Some(header) = icon.get(..6) else {
        return Err("the icon is too short to be an .ico".to_string());
    };
    if header[..4] != [0, 0, 1, 0] {
        return Err("the icon does not begin as an .ico does".to_string());
    }
    let count = usize::from(u16_at(header, 4));
    if count == 0 {
        return Err("the icon holds no image".to_string());
    }
    (0..count)
        .map(|index| {
            // ICONDIRENTRY: 12 bytes that a group repeats, then where the
            // image lies in the file.
            let entry = icon
                .get(6 + 16 * index..6 + 16 * (index + 1))
                .ok_or_else(|| format!("the icon's directory is cut short at image {index}"))?;
            let length = u32_at(entry, 8) as usize;
            let start = u32_at(entry, 12) as usize;
            let bytes = start
                .checked_add(length)
                .and_then(|end| icon.get(start..end))
                .ok_or_else(|| format!("image {index} of the icon lies past the file's end"))?;
            Ok(Image {
                entry: &entry[..12],
                bytes,
            })
        })
        .collect()
}

/// The group resource listing `images`: an `.ico` file's directory, with
/// each image's resource ID where the file gives its place.
fn group(images: &[Image]) -> Vec<u8> {
    let count = u16::try_from(images.len()).expect("an .ico holds at most 65535 images");
    let mut group = vec![0, 0, 1, 0];
    group.extend_from_slice(&count.to_le_bytes());
    for (index, image) in images.iter().enumerate() {
        group.extend_from_slice(image.entry);
        group.extend_from_slice(&image_id(index).to_le_bytes());
    }
    group
}

/// The version information: `VS_VERSIONINFO`, holding the version as numbers,
/// its text in a `StringFileInfo`, and in a `VarFileInfo` the language and code
/// page that text is in.
fn version_information(version: &Version, description: &Description) -> Vec<u8> {
    let file_name = format!("{}.exe", description.executable);
    let strings = [
        ("FileDescription", description.name),
        ("FileVersion", version.text),
        ("InternalName", description.executable),
        ("LegalCopyright", description.copyright),
        ("OriginalFilename", file_name.as_str()),
        ("ProductName", description.name),
        ("ProductVersion", version.text),
    ]
    .map(|(key, text)| block(key, Value::Text(text), &[]));
    let language_and_code_page = format!("{LANGUAGE:04X}{CODE_PAGE:04X}");
    let table = block(&language_and_code_page, Value::Empty, &strings);
    let string_file_info = block("StringFileInfo", Value::Empty, &[table]);
    let mut translation = LANGUAGE.to_le_bytes().to_vec();
    translation.extend_from_slice(&CODE_PAGE.to_le_bytes());
    let translation = block("Translation", Value::Bytes(&translation), &[]);
    let var_file_info = block("VarFileInfo", Value::Empty, &[translation]);
    block(
        "VS_VERSION_INFO",
        Value::Bytes(&fixed_file_info(version)),
        &[string_file_info, var_file_info],
    )
}

/// `VS_FIXEDFILEINFO`: the version as numbers, and what kind of file this
/// is. The file and product versions are the same, `MAJOR.MINOR.PATCH.0`,
/// and a pre-release is marked as one.
fn fixed_file_info(version: &Version) -> Vec<u8> {
    const SIGNATURE: u32 = 0xfeef_04bd;
    const STRUCTURE_VERSION: u32 = 0x0001_0000;
    // VS_FFI_FILEFLAGSMASK: which of the flags below mean anything.
    const FLAGS_MASK: u32 = 0x3f;
    const VS_FF_PRERELEASE: u32 = 0x2;
    // VOS_NT_WINDOWS32: a program for Windows NT, as every 32- and 64-bit
    // Windows is.
    const OPERATING_SYSTEM: u32 = 0x0004_0004;
    // VFT_APP: an application, with no subtype.
    const FILE_TYPE: u32 = 0x1;
    let [major, minor, patch] = version.numbers.map(u32::from);
    let most_significant = (major << 16) | minor;
    let least_significant = (patch << 16) | FOURTH_NUMBER;
    let flags = if version.pre_release {
        VS_FF_PRERELEASE
    } else {
        0
    };
    [
        SIGNATURE,
        STRUCTURE_VERSION,
        most_significant,
        least_significant,
        most_significant,
        least_significant,
        FLAGS_MASK,
        flags,
        OPERATING_SYSTEM,
        FILE_TYPE,
        0, // the subtype
        0, // the file's date, which nothing here records
        0,
    ]
    .iter()
    .flat_map(|field| field.to_le_bytes())
    .collect()
}

/// The value of a block of version information.
enum Value<'a> {
    Empty,
    Bytes(&'a [u8]),
    Text(&'a str),
}

/// One block of version information: its length, its value's length, its
/// type (0 for bytes, 1 for text), its key, its value and its children,
/// each starting on a four-byte boundary. The length takes in the padding
/// before each child, and none after the last; a value of text is measured
/// in UTF-16 units, its terminating zero among them. That is what
/// `VS_VERSIONINFO`'s documentation describes, and how `llvm-rc` writes it.
fn block(key: &str, value: Value, children: &[Vec<u8>]) -> Vec<u8> {
    let mut block = vec![0; 6];
    utf16_terminated(&mut block, key);
    pad(&mut block, 4);
    let (value_length, kind) = match value {
        Value::Empty => (0, 1),
        Value::Bytes(bytes) => {
            block.extend_from_slice(bytes);
            (bytes.len(), 0)
        }
        Value::Text(text) => (utf16_terminated(&mut block, text), 1),
    };
    for child in children {
        pad(&mut block, 4);
        block.extend_from_slice(child);
    }
    let length = u16::try_from(block.len()).expect("a block of version information is short");
    let value_length = u16::try_from(value_length).expect("a version string is short");
    block[0..2].copy_from_slice(&length.to_le_bytes());
    block[2..4].copy_from_slice(&value_length.to_le_bytes());
    block[4..6].copy_from_slice(&u16::to_le_bytes(kind));
    block
}

/// Appends `text` in UTF-16 with a terminating zero, and answers how many
/// units that took.
fn utf16_terminated(bytes: &mut Vec<u8>, text: &str) -> usize {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    for unit in &units {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    units.len()
}

/// Pads `bytes` with zeros to a multiple of `alignment`.
fn pad(bytes: &mut Vec<u8>, alignment: usize) {
    bytes.resize(bytes.len().next_multiple_of(alignment), 0);
}

/// The two sections of the object: the directory, and the resources.
struct Sections {
    /// `.rsrc$01`: the resources' directory, a tree of three levels - by
    /// type, by ID, by language - whose leaves are data entries.
    directory: Vec<u8>,
    /// `.rsrc$02`: the resources' bytes, each starting on an eight-byte
    /// boundary.
    data: Vec<u8>,
    /// For each resource, where its data entry lies in the directory, and
    /// where its bytes lie in the data: a data entry begins with its
    /// resource's address in the executable, which the linker writes there
    /// from a relocation.
    places: Vec<(u32, u32)>,
}

/// Lays `resources` out in the two sections, in order of type and ID, which
/// is the order the loader searches a directory's entries in. Each level of
/// the directory follows the one above it, and the data entries follow the
/// last, as `llvm-cvtres` lays them out.
fn sections(resources: &mut [Resource]) -> Sections {
    const TABLE: usize = 16;
    const ENTRY: usize = 8;
    const DATA_ENTRY: usize = 16;
    // The high bit of an entry's offset says that it leads to a table.
    const TO_A_TABLE: u32 = 0x8000_0000;

    resources.sort_by_key(|resource| (resource.kind, resource.id));
    let mut kinds: Vec<u16> = resources.iter().map(|resource| resource.kind).collect();
    kinds.dedup();
    let of_kind = |kind: u16| {
        resources
            .iter()
            .filter(move |resource| resource.kind == kind)
    };

    // Where each table and data entry begins, level by level.
    let mut end = TABLE + ENTRY * kinds.len();
    let mut next = |size: usize| {
        let start = end;
        end += size;
        start
    };
    let id_tables: Vec<usize> = kinds
        .iter()
        .map(|&kind| next(TABLE + ENTRY * of_kind(kind).count()))
        .collect();
    let language_tables: Vec<usize> = resources.iter().map(|_| next(TABLE + ENTRY)).collect();
    let data_entries: Vec<usize> = resources.iter().map(|_| next(DATA_ENTRY)).collect();
    let mut directory = vec![0; end];

    // The root: an entry for each type, leading to its table of IDs.
    table(&mut directory, 0, kinds.len());
    for (index, (&kind, &id_table)) in kinds.iter().zip(&id_tables).enumerate() {
        let at = TABLE + ENTRY * index;
        put_u32(&mut directory, at, u32::from(kind));
        put_u32(&mut directory, at + 4, TO_A_TABLE | offset(id_table));
    }
    // The IDs: an entry for each resource of the type, leading to its table of
    // languages.
    let mut resource_index = 0;
    for (&kind, &id_table) in kinds.iter().zip(&id_tables) {
        let count = of_kind(kind).count();
        table(&mut directory, id_table, count);
        for entry in 0..count {
            let at = id_table + TABLE + ENTRY * entry;
            let resource = &resources[resource_index];
            put_u32(&mut directory, at, u32::from(resource.id));
            put_u32(
                &mut directory,
                at + 4,
                TO_A_TABLE | offset(language_tables[resource_index]),
            );
            resource_index += 1;
        }
    }
    // The languages: one for each resource, leading to its data entry.
    let mut data = Vec::new();
    let mut places = Vec::new();
    for (index, resource) in resources.iter().enumerate() {
        let language_table = language_tables[index];
        table(&mut directory, language_table, 1);
        put_u32(&mut directory, language_table + TABLE, u32::from(LANGUAGE));
        put_u32(
            &mut directory,
            language_table + TABLE + 4,
            offset(data_entries[index]),
        );
        // The data entry: the resource's address, written by the linker,
        // its length, and a code page that nothing uses.
        let data_entry = data_entries[index];
        put_u32(&mut directory, data_entry + 4, offset(resource.bytes.len()));
        places.push((offset(data_entry), offset(data.len())));
        data.extend_from_slice(&resource.bytes);
        pad(&mut data, 8);
    }
    Sections {
        directory,
        data,
        places,
    }
}

/// Starts a table of the directory at `at`, with `count` entries by ID and
/// none by name. Its characteristics, time and version stay zero.
fn table(directory: &mut [u8], at: usize, count: usize) {
    let count = u16::try_from(count).expect("a table of resources has at most 65535 entries");
    directory[at + 14..at + 16].copy_from_slice(&count.to_le_bytes());
}

/// The COFF object holding `sections`, laid out as LLVM's `llvm-cvtres`
/// lays it out: the file header, the two section headers, the directory,
/// its relocations, the data from the next eight-byte boundary of the file,
/// and the symbol table. The symbols are `@feat.00`, a symbol for each
/// section, and one for each resource's bytes, named `$R` and its number in
/// six hexadecimal digits, which the relocations point at. Its time stamp
/// is zero, so that the same inputs make the same object.
fn coff(machine: &Machine, sections: &Sections) -> Vec<u8> {
    const FILE_HEADER: usize = 20;
    const SECTION_HEADER: usize = 40;
    const RELOCATION: usize = 10;
    // Symbols are counted from zero: `@feat.00`, then each section's symbol
    // with its auxiliary record, then the resources'.
    const FIRST_RESOURCE_SYMBOL: usize = 5;
    // IMAGE_SYM_ABSOLUTE, the section "number" of a symbol that is a value
    // and not a place.
    const ABSOLUTE: u16 = 0xffff;

    let relocations = sections.places.len();
    let directory_at = FILE_HEADER + 2 * SECTION_HEADER;
    let relocations_at = directory_at + sections.directory.len();
    let data_at = (relocations_at + RELOCATION * relocations).next_multiple_of(8);
    let symbols_at = data_at + sections.data.len();
    let symbols = FIRST_RESOURCE_SYMBOL + relocations;
    let relocations = u16::try_from(relocations).expect("a few resources, not 65535");

    let mut object = Vec::new();
    object.extend_from_slice(&machine.id.to_le_bytes());
    object.extend_from_slice(&2u16.to_le_bytes());
    object.extend_from_slice(&0u32.to_le_bytes()); // the time stamp
    object.extend_from_slice(&offset(symbols_at).to_le_bytes());
    object.extend_from_slice(&offset(symbols).to_le_bytes());
    object.extend_from_slice(&0u16.to_le_bytes()); // no optional header
    object.extend_from_slice(&FILE_CHARACTERISTICS.to_le_bytes());
    section_header(
        &mut object,
        b".rsrc$01",
        &sections.directory,
        directory_at,
        (relocations_at, relocations),
    );
    section_header(&mut object, b".rsrc$02", &sections.data, data_at, (0, 0));
    object.extend_from_slice(&sections.directory);
    for (index, &(data_entry, _)) in sections.places.iter().enumerate() {
        object.extend_from_slice(&data_entry.to_le_bytes());
        object.extend_from_slice(&offset(FIRST_RESOURCE_SYMBOL + index).to_le_bytes());
        object.extend_from_slice(&machine.image_relative.to_le_bytes());
    }
    pad(&mut object, 8);
    object.extend_from_slice(&sections.data);

    symbol(&mut object, b"@feat.00", FEATURES, ABSOLUTE, 0);
    for (number, (name, bytes, relocations)) in [
        (b".rsrc$01", &sections.directory, relocations),
        (b".rsrc$02", &sections.data, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let number = u16::try_from(number + 1).expect("two sections");
        symbol(&mut object, name, 0, number, 1);
        // The auxiliary record of a section's symbol: the section's length
        // and number of relocations, then nothing that applies.
        object.extend_from_slice(&offset(bytes.len()).to_le_bytes());
        object.extend_from_slice(&relocations.to_le_bytes());
        object.extend_from_slice(&[0; 12]);
    }
    for (index, &(_, data)) in sections.places.iter().enumerate() {
        let name = format!("$R{index:06X}");
        let name: [u8; 8] = name.as_bytes().try_into().expect("$R and six digits");
        symbol(&mut object, &name, data, 2, 0);
    }
    // The string table, which no name here is long enough to need: four
    // zero bytes, as `llvm-cvtres` writes it.
    object.extend_from_slice(&[0; 4]);
    object
}

/// Appends a section header for a section named `name` holding `bytes`,
/// which lie at `at` in the object, with `relocations` - where they lie, and
/// how many there are - after them.
fn section_header(
    object: &mut Vec<u8>,
    name: &[u8; 8],
    bytes: &[u8],
    at: usize,
    relocations: (usize, u16),
) {
    object.extend_from_slice(name);
    object.extend_from_slice(&0u32.to_le_bytes()); // no virtual size in an object
    object.extend_from_slice(&0u32.to_le_bytes()); // nor a virtual address
    object.extend_from_slice(&offset(bytes.len()).to_le_bytes());
    object.extend_from_slice(&offset(at).to_le_bytes());
    object.extend_from_slice(&offset(relocations.0).to_le_bytes());
    object.extend_from_slice(&0u32.to_le_bytes()); // no line numbers
    object.extend_from_slice(&relocations.1.to_le_bytes());
    object.extend_from_slice(&0u16.to_le_bytes());
    object.extend_from_slice(&SECTION_CHARACTERISTICS.to_le_bytes());
}

/// Appends a symbol with no type, local to the object, as every symbol
/// here is.
fn symbol(object: &mut Vec<u8>, name: &[u8; 8], value: u32, section: u16, auxiliary: u8) {
    // IMAGE_SYM_CLASS_STATIC.
    const STATIC: u8 = 3;
    object.extend_from_slice(name);
    object.extend_from_slice(&value.to_le_bytes());
    object.extend_from_slice(&section.to_le_bytes());
    object.extend_from_slice(&0u16.to_le_bytes());
    object.push(STATIC);
    object.push(auxiliary);
}

/// An offset or a length within the object, as the 32 bits COFF gives one.
fn offset(value: usize) -> u32 {
    u32::try_from(value).expect("the object is far smaller than 4 GiB")
}

/// Writes `value` at `at` in `bytes`.
fn put_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// The 16-bit number at `at` in `bytes`.
fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// The 32-bit number at `at` in `bytes`.
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}
