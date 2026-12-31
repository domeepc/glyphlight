//! Reads binary glTF into a `Rig`, turned to z up. A file is not trusted: every count is bounded before anything is
//! made for it, and every offset checked.
//!
//! Morph targets, textures and a second set of joints (`JOINTS_1`) are left out.
use super::mesh::{Material, Vertex};
use super::rig::{Bind, Clip, Ease, Keys, Part, Rig, Track, Transform};
use glam::{Affine3A, Mat4, Quat, Vec3, Vec4, vec3};

type Read<T> = Result<T, &'static str>;

/// The most nodes, and the most of all vertices, indices and key values together: many primitives may share one
/// accessor, and each copy costs memory.
const NODES: usize = 4096;
const VERTICES: usize = 1 << 20;
const INDICES: usize = 1 << 22;
const KEYS: usize = 1 << 20;
const PARTS: usize = 4096;
const JSON: usize = 8 << 20;
const DEPTH: usize = 64;
/// Keys are looked up by going through them, so an object may not have a great many.
const MEMBERS: usize = 1024;
const LIMIT: f64 = 1e6;

// --- JSON ---

enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

const BAD: &str = "bad JSON";

struct Text<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Text<'_> {
    fn peek(&mut self) -> Read<u8> {
        while self.bytes.get(self.at).is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
        self.bytes.get(self.at).copied().ok_or(BAD)
    }

    fn eat(&mut self, byte: u8) -> Read<bool> {
        let there = self.peek()? == byte;
        self.at += there as usize;
        Ok(there)
    }

    fn value(&mut self, depth: usize) -> Read<Json> {
        if depth > DEPTH {
            return Err("JSON nested too deep");
        }
        match self.peek()? {
            b'{' => {
                self.at += 1;
                let mut map = Vec::new();
                while !self.eat(b'}')? {
                    if !map.is_empty() && !self.eat(b',')? {
                        return Err(BAD);
                    }
                    if self.peek()? != b'"' {
                        return Err(BAD);
                    }
                    let key = self.string()?;
                    if !self.eat(b':')? {
                        return Err(BAD);
                    }
                    if map.len() >= MEMBERS {
                        return Err("a file too large");
                    }
                    map.push((key, self.value(depth + 1)?));
                }
                Ok(Json::Map(map))
            }
            b'[' => {
                self.at += 1;
                let mut list = Vec::new();
                while !self.eat(b']')? {
                    if !list.is_empty() && !self.eat(b',')? {
                        return Err(BAD);
                    }
                    list.push(self.value(depth + 1)?);
                }
                Ok(Json::List(list))
            }
            b'"' => Ok(Json::Str(self.string()?)),
            _ => {
                let rest = &self.bytes[self.at..];
                for (word, value) in [("null", Json::Null), ("true", Json::Bool(true)), ("false", Json::Bool(false))] {
                    if rest.starts_with(word.as_bytes()) {
                        self.at += word.len();
                        return Ok(value);
                    }
                }
                let len = rest.iter().take_while(|b| b"+-.eE0123456789".contains(b)).count();
                self.at += len;
                let number = std::str::from_utf8(&rest[..len]).ok().and_then(|s| s.parse().ok());
                number.map(Json::Num).ok_or(BAD)
            }
        }
    }

    /// From the opening quote.
    fn string(&mut self) -> Read<String> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at).ok_or(BAD)?;
            self.at += 1;
            match byte {
                b'"' => return Ok(String::from_utf8_lossy(&out).into_owned()),
                b'\\' => {
                    let escape = *self.bytes.get(self.at).ok_or(BAD)?;
                    self.at += 1;
                    let ch = match escape {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let mut code = self.hex()?;
                            // A pair of halves makes one character above 0xFFFF.
                            if (0xD800..0xDC00).contains(&code) && self.bytes[self.at..].starts_with(b"\\u") {
                                self.at += 2;
                                let low = self.hex()?;
                                code = 0x10000 + ((code - 0xD800) << 10) + (low.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            char::from_u32(code).unwrap_or('\u{FFFD}')
                        }
                        other => other as char,
                    };
                    out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                }
                other => out.push(other),
            }
        }
    }

    fn hex(&mut self) -> Read<u32> {
        let digits = self.bytes.get(self.at..self.at + 4).ok_or(BAD)?;
        self.at += 4;
        std::str::from_utf8(digits).ok().and_then(|s| u32::from_str_radix(s, 16).ok()).ok_or(BAD)
    }
}

static NOTHING: Json = Json::Null;

impl Json {
    /// The value under a key; null if there is none or this is no object.
    fn key(&self, key: &str) -> &Json {
        match self {
            Json::Map(map) => map.iter().find(|(k, _)| k == key).map_or(&NOTHING, |(_, v)| v),
            _ => &NOTHING,
        }
    }

    /// The elements of a list; none if this is no list.
    fn list(&self) -> &[Json] {
        match self {
            Json::List(list) => list,
            _ => &[],
        }
    }

    fn at(&self, i: usize) -> Read<&Json> {
        self.list().get(i).ok_or("an index leads nowhere")
    }

    fn str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => "",
        }
    }

    fn there(&self) -> bool {
        !matches!(self, Json::Null)
    }

    /// A whole number, or `missing` if there is none.
    fn int(&self, missing: usize) -> Read<usize> {
        match *self {
            Json::Null => Ok(missing),
            Json::Num(n) if n >= 0.0 && n <= u32::MAX as f64 && n.fract() == 0.0 => Ok(n as usize),
            _ => Err("a count or index is not a whole number"),
        }
    }

    fn index(&self) -> Read<usize> {
        self.int(usize::MAX).and_then(|i| if i == usize::MAX { Err("an index is missing") } else { Ok(i) })
    }

    /// A list of exactly `N` finite numbers, or `missing`.
    fn numbers<const N: usize>(&self, missing: [f32; N]) -> Read<[f32; N]> {
        if !self.there() {
            return Ok(missing);
        }
        let mut out = missing;
        if self.list().len() != N {
            return Err("a list of the wrong length");
        }
        for (out, v) in out.iter_mut().zip(self.list()) {
            *out = match *v {
                Json::Num(n) if n.abs() <= LIMIT => n as f32,
                _ => return Err("a number is not finite or is beyond a million"),
            };
        }
        Ok(out)
    }
}

// --- Buffers ---

const FLOAT: usize = 5126;
const BYTE: usize = 5120;
const UBYTE: usize = 5121;
const SHORT: usize = 5122;
const USHORT: usize = 5123;
const UINT: usize = 5125;

struct File<'a> {
    accessors: &'a [Json],
    views: &'a [Json],
    materials: &'a [Json],
    bin: &'a [u8],
}

struct Numbers {
    /// `wide` to an element; normalised integers already scaled.
    values: Vec<f64>,
    wide: usize,
    component: usize,
    normalized: bool,
}

impl Numbers {
    fn elements(&self) -> usize {
        self.values.len() / self.wide
    }

    /// Floats, or integers that stand for parts of one.
    fn real(self) -> Read<Self> {
        if self.component == FLOAT || self.normalized { Ok(self) } else { Err("an accessor of the wrong kind") }
    }
}

impl File<'_> {
    /// The elements of an accessor, which must have `wide` numbers each and no more than `most` of them.
    fn read(&self, accessor: &Json, wide: usize, most: usize) -> Read<Numbers> {
        let a = self.accessors.get(accessor.index()?).ok_or("an index leads nowhere")?;
        if a.key("sparse").there() {
            return Err("sparse accessors are not supported");
        }
        let kind = match a.key("type").str() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => 0,
        };
        let component = a.key("componentType").int(0)?;
        let size = match component {
            BYTE | UBYTE => 1,
            SHORT | USHORT => 2,
            UINT | FLOAT => 4,
            _ => return Err("an unknown component type"),
        };
        if kind != wide {
            return Err("an accessor of the wrong type");
        }
        let count = a.key("count").int(0)?;
        if count == 0 || count > most {
            return Err("an accessor that is empty, or a file too large");
        }
        if !a.key("bufferView").there() {
            return Err("an accessor without a buffer view");
        }
        let view = self.views.get(a.key("bufferView").index()?).ok_or("an index leads nowhere")?;
        if view.key("buffer").int(0)? != 0 {
            return Err("external buffers are not supported");
        }
        let element = size * wide;
        let stride = view.key("byteStride").int(element)?;
        let (start, length) = (view.key("byteOffset").int(0)?, view.key("byteLength").int(0)?);
        let offset = a.key("byteOffset").int(0)?;
        let end = stride.checked_mul(count - 1).and_then(|n| n.checked_add(offset)?.checked_add(element));
        let view = start.checked_add(length).and_then(|end| self.bin.get(start..end));
        let (Some(view), Some(end)) = (view, end) else { return Err("a buffer view beyond the file") };
        if stride < element || end > view.len() {
            return Err("an accessor beyond its buffer view");
        }
        let normalized = matches!(a.key("normalized"), Json::Bool(true));
        let mut values = Vec::with_capacity(count * wide);
        for i in 0..count {
            for c in 0..wide {
                let at = offset + stride * i + size * c;
                let b = &view[at..at + size];
                let (raw, whole) = match component {
                    BYTE => (b[0] as i8 as f64, 127.0),
                    UBYTE => (b[0] as f64, 255.0),
                    SHORT => (i16::from_le_bytes([b[0], b[1]]) as f64, 32767.0),
                    USHORT => (u16::from_le_bytes([b[0], b[1]]) as f64, 65535.0),
                    UINT => (u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64, u32::MAX as f64),
                    _ => (f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64, 1.0),
                };
                let value = if normalized && component != FLOAT { (raw / whole).max(-1.0) } else { raw };
                if component == FLOAT && (value.is_nan() || value.abs() > LIMIT) {
                    return Err("a number is not finite or is beyond a million");
                }
                values.push(value);
            }
        }
        Ok(Numbers { values, wide, component, normalized })
    }

    /// Positions, normals and translations: glTF's y up turned to z up.
    fn points(&self, accessor: &Json, most: usize) -> Read<Vec<Vec3>> {
        let n = self.read(accessor, 3, most)?.real()?;
        Ok(n.values.as_chunks::<3>().0.iter().map(|v| up(vec3(v[0] as f32, v[1] as f32, v[2] as f32))).collect())
    }
}

fn up(v: Vec3) -> Vec3 {
    vec3(v.x, -v.z, v.y)
}

fn up_turn(q: Quat) -> Quat {
    Quat::from_xyzw(q.x, -q.z, q.y, q.w)
}

/// A scale has no direction to turn, only axes to swap.
fn up_scale(v: Vec3) -> Vec3 {
    vec3(v.x, v.z, v.y)
}

fn up_matrix(m: Affine3A) -> Affine3A {
    let turn = Affine3A::from_cols(Vec3::X.into(), Vec3::Z.into(), Vec3::NEG_Y.into(), Vec3::ZERO.into());
    turn * m * turn.inverse()
}

fn matrix(values: [f32; 16]) -> Affine3A {
    Affine3A::from_mat4(Mat4::from_cols_array(&values))
}

/// Blender shows colours to the eye and writes them as light; a `Batch` holds what is shown.
fn shown(light: f32) -> f32 {
    let c = light.clamp(0.0, 1.0);
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

fn material(name: &str) -> Material {
    use Material::*;
    let name = name.split('.').next().unwrap_or("").to_ascii_lowercase();
    let all = [
        ("stone", Stone),
        ("wood", Wood),
        ("water", Water),
        ("ground", Ground),
        ("cloth", Cloth),
        ("flesh", Flesh),
        ("glow", Glow),
        ("bone", Bone),
        ("paper", Paper),
        ("glass", Glass),
        ("metal", Metal),
        ("ice", Ice),
    ];
    all.into_iter().find(|(n, _)| *n == name).map_or(Cloth, |(_, m)| m)
}

// --- The file ---

/// The JSON and the binary chunk.
fn chunks(bytes: &[u8]) -> Read<(&[u8], &[u8])> {
    let word = |at: usize| {
        let b = bytes.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    const CUT: &str = "the file is cut short";
    if bytes.get(..4) != Some(b"glTF") || word(4) != Some(2) {
        return Err("not a binary glTF 2 file (.glb)");
    }
    if word(8).is_none_or(|n| n > bytes.len()) {
        return Err(CUT);
    }
    let chunk = |at: usize, kind: usize| -> Option<&[u8]> {
        let n = word(at)?;
        if word(at + 4)? != kind {
            return None;
        }
        bytes.get(at + 8..(at + 8).checked_add(n)?)
    };
    let json = chunk(12, 0x4E4F_534A).ok_or(CUT)?;
    if json.len() > JSON {
        return Err("a file too large");
    }
    let next = 20 + json.len();
    let bin = if next < bytes.len() { chunk(next, 0x004E_4942).ok_or(CUT)? } else { &[] };
    Ok((json, bin))
}

pub(crate) fn load(bytes: &[u8]) -> Read<Rig> {
    let (json, bin) = chunks(bytes)?;
    let mut text = Text { bytes: json, at: 0 };
    let json = &text.value(0)?;
    let of_all = |key| json.key(key).list();
    let file =
        File { accessors: of_all("accessors"), views: of_all("bufferViews"), materials: of_all("materials"), bin };
    if !json.key("extensionsRequired").list().is_empty() {
        return Err("the file needs an extension, such as Draco compression: export without it");
    }
    let buffers = json.key("buffers").list();
    if buffers.len() > 1 || buffers.iter().any(|b| b.key("uri").there()) {
        return Err("external buffers are not supported");
    }

    // Nodes, each a bone, a parent before its children.
    let nodes = json.key("nodes").list();
    if nodes.len() > NODES {
        return Err("a file too large");
    }
    let mut parent = vec![None; nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        for child in node.key("children").list() {
            let child = child.index()?;
            if parent.get_mut(child).ok_or("an index leads nowhere")?.replace(i).is_some() {
                return Err("a node with two parents");
            }
        }
    }
    let mut order: Vec<usize> = (0..nodes.len()).filter(|&i| parent[i].is_none()).collect();
    let mut next = 0;
    while let Some(&i) = order.get(next) {
        next += 1;
        for child in nodes[i].key("children").list() {
            order.push(child.index()?);
        }
    }
    // With one parent each, what no root leads to goes round in a ring.
    if order.len() != nodes.len() {
        return Err("nodes that are their own ancestors");
    }
    let mut bone = vec![0; nodes.len()];
    let mut rig = Rig::default();
    for &i in &order {
        let node = &nodes[i];
        let (scale, turn, pos) = if node.key("matrix").there() {
            matrix(node.key("matrix").numbers([0.0; 16])?).to_scale_rotation_translation()
        } else {
            let [x, y, z] = node.key("translation").numbers([0.0; 3])?;
            let turn = Vec4::from(node.key("rotation").numbers([0.0, 0.0, 0.0, 1.0])?);
            let turn = turn.try_normalize().ok_or("a rotation of no length")?;
            let s = node.key("scale").numbers([1.0; 3])?;
            (Vec3::from(s), Quat::from_vec4(turn), vec3(x, y, z))
        };
        if !(scale.is_finite() && turn.is_finite() && pos.is_finite()) {
            return Err("a matrix that cannot be taken apart");
        }
        let rest = Transform { pos: up(pos), turn: up_turn(turn), scale: up_scale(scale) };
        bone[i] = rig.add_bone(node.key("name").str(), parent[i].map(|p| bone[p]), rest);
    }
    let of = |node: &Json| -> Read<usize> { bone.get(node.index()?).copied().ok_or("an index leads nowhere") };

    let mut joint_room = 4 * NODES;
    for skin in json.key("skins").list() {
        let joints = skin.key("joints").list();
        joint_room = joint_room.checked_sub(joints.len()).ok_or("a file too large")?;
        if joints.is_empty() || joints.len() > NODES {
            return Err("a skin without joints, or a file too large");
        }
        let inverse = skin.key("inverseBindMatrices");
        let inverse = if inverse.there() { Some(file.read(inverse, 16, NODES)?.real()?) } else { None };
        if inverse.as_ref().is_some_and(|m| m.elements() < joints.len()) {
            return Err("fewer bind matrices than joints");
        }
        let mut made = Vec::with_capacity(joints.len());
        for (j, joint) in joints.iter().enumerate() {
            let joint = of(joint)?;
            let bind = inverse.as_ref().map_or(Affine3A::IDENTITY, |m| {
                up_matrix(matrix(std::array::from_fn(|c| m.values[j * 16 + c] as f32)))
            });
            rig.mark_joint(joint);
            made.push((joint, bind));
        }
        rig.skins.push(made);
    }

    let (mut vertex_room, mut index_room) = (VERTICES, INDICES);
    for &i in &order {
        let node = &nodes[i];
        if !node.key("mesh").there() {
            continue;
        }
        let mesh = json.key("meshes").at(node.key("mesh").index()?)?;
        let skin = node.key("skin");
        let skin = if skin.there() { Some(skin.index()?) } else { None };
        if skin.is_some_and(|s| s >= rig.skins.len()) {
            return Err("an index leads nowhere");
        }
        for primitive in mesh.key("primitives").list() {
            if primitive.key("mode").int(4)? != 4 {
                return Err("only triangles can be drawn");
            }
            if rig.parts.len() >= PARTS {
                return Err("a file too large");
            }
            let part = part(&file, primitive, skin.map(|s| (s, rig.skins[s].len())), bone[i], vertex_room, index_room)?;
            vertex_room -= part.vertices.len();
            index_room -= part.indices.len();
            rig.parts.push(part);
        }
    }

    let mut key_room = KEYS;
    for animation in json.key("animations").list() {
        let mut tracks = Vec::new();
        for channel in animation.key("channels").list() {
            let target = channel.key("target");
            let path = target.key("path").str();
            // A channel for morph weights, or for nothing, has no bone to move.
            if !target.key("node").there() || !matches!(path, "translation" | "rotation" | "scale") {
                continue;
            }
            let sampler = animation.key("samplers").at(channel.key("sampler").index()?)?;
            let ease = match sampler.key("interpolation").str() {
                "STEP" => Ease::Step,
                "CUBICSPLINE" => Ease::Cubic,
                "" | "LINEAR" => Ease::Linear,
                _ => return Err("an unknown interpolation"),
            };
            let times = file.read(sampler.key("input"), 1, key_room)?.real()?;
            let times: Vec<f32> = times.values.iter().map(|&t| t as f32).collect();
            if times[0] < 0.0 || times.windows(2).any(|w| w[1] <= w[0]) {
                return Err("key times that do not rise");
            }
            let values = times.len() * if ease == Ease::Cubic { 3 } else { 1 };
            key_room = key_room.checked_sub(values).ok_or("a file too large")?;
            let wide = if path == "rotation" { 4 } else { 3 };
            let output = file.read(sampler.key("output"), wide, values)?.real()?;
            if output.elements() != values {
                return Err("keys and times of different number");
            }
            let vectors = output.values.chunks_exact(wide).map(|v| vec3(v[0] as f32, v[1] as f32, v[2] as f32));
            let keys = match path {
                "translation" => Keys::Pos(vectors.map(up).collect()),
                // Cubic tangents are differences of scales: they swap as scales do.
                "scale" => Keys::Scale(vectors.map(up_scale).collect()),
                _ => {
                    let mut turns = Vec::with_capacity(values);
                    for (k, v) in output.values.as_chunks::<4>().0.iter().enumerate() {
                        let q = up_turn(Quat::from_vec4(Vec4::from(std::array::from_fn::<f32, 4, _>(|c| v[c] as f32))));
                        // Of a cubic key only the middle one is a rotation; the others are its tangents.
                        let tangent = ease == Ease::Cubic && k % 3 != 1;
                        if !tangent && q.length_squared() < 1e-6 {
                            return Err("a rotation of no length");
                        }
                        turns.push(if tangent { q } else { q.normalize() });
                    }
                    Keys::Turn(turns)
                }
            };
            tracks.push(Track { bone: of(target.key("node"))?, times, keys, ease });
        }
        rig.clips.push(Clip { name: animation.key("name").str().into(), tracks });
    }
    Ok(rig)
}

fn part(
    file: &File,
    primitive: &Json,
    skin: Option<(usize, usize)>,
    node: usize,
    vertex_room: usize,
    index_room: usize,
) -> Read<Part> {
    let attributes = primitive.key("attributes");
    let positions = file.points(attributes.key("POSITION"), vertex_room)?;
    let count = positions.len();
    let same = |n: &Numbers| if n.elements() == count { Ok(()) } else { Err("attributes of different lengths") };

    let indices: Vec<u32> = if primitive.key("indices").there() {
        let n = file.read(primitive.key("indices"), 1, index_room)?;
        if !matches!(n.component, UBYTE | USHORT | UINT) || n.normalized {
            return Err("an accessor of the wrong kind");
        }
        n.values.iter().map(|&i| i as u32).collect()
    } else {
        (0..count.min(index_room) as u32).collect()
    };
    if !indices.len().is_multiple_of(3) || indices.iter().any(|&i| i as usize >= count) {
        return Err("indices that do not make triangles of the vertices");
    }

    let normals = if attributes.key("NORMAL").there() {
        let normals = file.points(attributes.key("NORMAL"), count)?;
        if normals.len() != count {
            return Err("attributes of different lengths");
        }
        normals
    } else {
        let mut sums = vec![Vec3::ZERO; count];
        for t in indices.as_chunks::<3>().0.iter() {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| positions[i as usize]);
            for &i in t {
                sums[i as usize] += (b - a).cross(c - a);
            }
        }
        sums
    };

    let painted = primitive.key("material");
    let (mut name, mut base) = ("", [1.0; 4]);
    if painted.there() {
        let painted = file.materials.get(painted.index()?).ok_or("an index leads nowhere")?;
        name = painted.key("name").str();
        base = painted.key("pbrMetallicRoughness").key("baseColorFactor").numbers([1.0; 4])?;
    }
    let material = material(name) as u8 as f32;
    let colors = attributes.key("COLOR_0");
    let colors = if colors.there() {
        let kind = file.accessors.get(colors.index()?).ok_or("an index leads nowhere")?.key("type").str();
        let wide = if kind == "VEC3" { 3 } else { 4 };
        let colors = file.read(colors, wide, count)?.real()?;
        same(&colors)?;
        Some(colors)
    } else {
        None
    };

    let vertices = (0..count)
        .map(|i| {
            let own = colors.as_ref().map_or(Vec3::ONE, |c| {
                let v = &c.values[i * c.wide..];
                vec3(v[0] as f32, v[1] as f32, v[2] as f32)
            });
            let light = vec3(base[0], base[1], base[2]) * own;
            let mut color = vec3(shown(light.x), shown(light.y), shown(light.z));
            // Pure black is how the renderer marks a contact shadow, and the tracer drops it.
            if color.max_element() < 0.02 {
                color = Vec3::splat(0.02);
            }
            let normal = normals[i].try_normalize().unwrap_or(Vec3::Z);
            Vertex { pos: positions[i], normal, color, material }
        })
        .collect();

    let Some((skin, joint_count)) = skin else {
        return Ok(Part { bind: Bind::Rigid(node), vertices, indices, shadowless: Vec::new(), weights: Vec::new() });
    };
    let joints = file.read(attributes.key("JOINTS_0"), 4, count)?;
    let much = file.read(attributes.key("WEIGHTS_0"), 4, count)?.real()?;
    same(&joints)?;
    same(&much)?;
    if !matches!(joints.component, UBYTE | USHORT) || joints.normalized {
        return Err("an accessor of the wrong kind");
    }
    let mut weights = Vec::with_capacity(count);
    for (joints, much) in joints.values.as_chunks::<4>().0.iter().zip(much.values.as_chunks::<4>().0.iter()) {
        let mut at = [0u16; 4];
        let mut w = [0.0f32; 4];
        for k in 0..4 {
            w[k] = (much[k] as f32).max(0.0);
            if w[k] > 0.0 {
                if joints[k] as usize >= joint_count {
                    return Err("a vertex follows a joint its skin lacks");
                }
                at[k] = joints[k] as u16;
            }
        }
        let sum: f32 = w.iter().sum();
        // A vertex that follows nothing stays with the first joint.
        w = if sum > 1e-6 { w.map(|w| w / sum) } else { [1.0, 0.0, 0.0, 0.0] };
        weights.push((at, w));
    }
    Ok(Part { bind: Bind::Skin(skin), vertices, indices, shadowless: Vec::new(), weights })
}

/// A rig as a `Batch`, for tests.
#[cfg(test)]
fn drawn(rig: &Rig, pose: &super::rig::Pose) -> super::mesh::Batch {
    let mut out = super::mesh::Batch::default();
    rig.draw(pose, &Default::default(), &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIGURE: &[u8] = include_bytes!("../tests/figure.glb");

    #[test]
    fn the_figure_loads_stands_and_walks() {
        let rig = Rig::load(FIGURE).unwrap();
        let (walk, idle) = (rig.clip("walk").unwrap(), rig.clip("idle").unwrap());
        assert!((rig.duration(walk) - 1.0).abs() < 0.01 && rig.duration(idle) > 2.0);
        assert!(["hips", "head", "hand.L", "foot.R"].iter().all(|b| rig.bone(b).is_some()));
        // Skinned at rest it is as modelled: about 1.7 high, its feet on the ground, its face to -y.
        let rest = drawn(&rig, &rig.rest());
        let skinned: Vec<Vec3> = rig.parts.iter().flat_map(|p| p.vertices.iter().map(|v| v.pos)).collect();
        for (i, part) in rig.parts.iter().enumerate().filter(|(_, p)| matches!(p.bind, Bind::Skin(_))) {
            let base: usize = rig.parts[..i].iter().map(|p| p.vertices.len()).sum();
            for (k, v) in part.vertices.iter().enumerate() {
                assert!(rest.vertices[base + k].pos.distance(v.pos) < 1e-4);
            }
        }
        assert_eq!(rest.vertices.len(), skinned.len());
        // The coat is the colour Blender showed it in, not the linear one of the file.
        assert!(rest.vertices.iter().any(|v| v.color.distance(vec3(0.72, 0.2, 0.14)) < 0.005));
        let low = rest.vertices.iter().fold(9.0f32, |a, v| a.min(v.pos.z));
        let high = rest.vertices.iter().fold(0.0f32, |a, v| a.max(v.pos.z));
        assert!(low.abs() < 0.01 && (1.6..1.85).contains(&high), "{low} {high}");
        let foot = rig.bone("foot.L").unwrap();
        let at = |t| rig.bone_at(&rig.sample(walk, t, true), &Default::default(), foot).translation;
        // The left foot strikes ahead, is behind half a second on, and the loop closes.
        assert!(at(0.0).y < -0.2 && at(0.6).y > 0.2 && at(0.0).distance(at(1.0)) < 1e-4);
        assert!(drawn(&rig, &rig.sample(walk, 0.3, true)).vertices.iter().all(|v| v.pos.is_finite()));
    }

    #[test]
    fn a_broken_file_is_refused_or_read_without_a_crash() {
        for n in 0..FIGURE.len() {
            assert!(Rig::load(&FIGURE[..n]).is_err(), "{n}");
        }
        let mut bytes = FIGURE.to_vec();
        // All of the JSON and the head of the binary, then steps through the rest.
        let (json, _) = chunks(FIGURE).unwrap();
        for i in (0..json.len() + 64).step_by(7).chain((json.len() + 64..bytes.len()).step_by(211)) {
            for flip in [1, 0x80, 0xFF] {
                bytes[i] ^= flip;
                if let Ok(rig) = Rig::load(&bytes) {
                    for clip in 0..rig.clips.len() {
                        drawn(&rig, &rig.sample(clip, 0.37, true));
                    }
                }
                bytes[i] ^= flip;
            }
        }
    }

    /// A file of this JSON and no binary.
    fn glb(json: &str) -> Vec<u8> {
        let n = json.len() as u32;
        let words = [2, 20 + n, n, 0x4E4F_534A].map(u32::to_le_bytes).concat();
        [b"glTF", &words[..], json.as_bytes()].concat()
    }

    #[test]
    fn hostile_json_is_refused() {
        let deep = "[".repeat(100_000);
        for bad in [
            deep.as_str(),
            r#"{"nodes":[{"children":[1]},{"children":[0]}]}"#,
            r#"{"nodes":[{"children":[1]},{},{"children":[1]}]}"#,
            r#"{"nodes":[{"children":[7]}]}"#,
            r#"{"nodes":[{"translation":[1e99,0,0]}]}"#,
            r#"{"nodes":[{"rotation":[0,0,0,0]}]}"#,
            r#"{"extensionsRequired":["KHR_draco_mesh_compression"]}"#,
            r#"{"buffers":[{"uri":"a.bin"}]}"#,
            r#"{"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
                "accessors":[{"count":4000000000,"type":"VEC3","componentType":5126,"bufferView":0}]}"#,
        ] {
            assert!(Rig::load(&glb(bad)).is_err(), "{}", &bad[..bad.len().min(80)]);
        }
        assert!(Rig::load(&glb(r#"{"nodes":[{"name":"a\u00e9\ud83d\ude00"}]}"#)).unwrap().bone("aé😀").is_some());
    }
}
