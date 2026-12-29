//! CustomHats: the hats of The Other Roles, from the list on GitHub to the head of a player and the wardrobe.
//! Differences: the checksums are read in the background and four files come at the same time, a hat is only there when its picture is,
//! an early question for a hat no longer ends the loading, and the test hat of the freeplay is made once and not at every change.
use il2::{meta::field_offset, own_class};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, time::SystemTime};
use tor_rules::prelude::*;
use d::CustomHatManager as M;
use d::HatManagerPatches as P;
use tor::CustomHatManager as Net;

const REPOSITORY: &str = "https://raw.githubusercontent.com/TheOtherRolesAU/TheOtherHats/master";
const INNERSLOTH: &str = "Innersloth Hats";
const DEVELOPER: &str = "Developer Hats";

own_class! { pub struct CustomHatBody: CustomHat = "TheOtherRoles.Modules.CustomHats.CustomHat" {
    Author: Str = Str::NULL, Name: Str = Str::NULL, Package: Str = Str::NULL, Condition: Str = Str::NULL,
    Bounce: bool = false, Adaptive: bool = false, Behind: bool = false,
    Resource: Str = Str::NULL, BackResource: Str = Str::NULL, ClimbResource: Str = Str::NULL, FlipResource: Str = Str::NULL, BackFlipResource: Str = Str::NULL,
    ResHashA: Str = Str::NULL, ResHashB: Str = Str::NULL, ResHashC: Str = Str::NULL, ResHashF: Str = Str::NULL, ResHashBf: Str = Str::NULL,
} }
own_class! { pub struct HatExtensionBody: HatExtension = "TheOtherRoles.Modules.CustomHats.HatExtension" {
    Author: Str = Str::NULL, Package: Str = Str::NULL, Condition: Str = Str::NULL, FlipImage: Sprite = Sprite::NULL, BackFlipImage: Sprite = Sprite::NULL, Adaptive: bool = false,
} }
own_class! { pub struct SkinsConfigFileBody: SkinsConfigFile = "TheOtherRoles.Modules.CustomHats.SkinsConfigFile" { Hats: List_CustomHat = List_CustomHat::NULL } }
own_fn! { pub fn new_hat = new "TheOtherRoles.Modules.CustomHats.CustomHat|"; () -> CustomHat { CustomHatBody::default().make() } }
own_fn! { pub fn new_extension = new "TheOtherRoles.Modules.CustomHats.HatExtension|"; () -> HatExtension { HatExtensionBody::default().make() } }
own_fn! { pub fn new_file = new "TheOtherRoles.Modules.CustomHats.SkinsConfigFile|"; () -> SkinsConfigFile { SkinsConfigFileBody::default().make() } }

fn folder() -> PathBuf { il2::host::path(il2::host::Dir::Game).join("TheOtherHats") }
own_fn! { pub fn RepositoryUrl = call Net::M_RepositoryUrl; () -> Str { Str::new(REPOSITORY) } }
own_fn! { pub fn CustomSkinsDirectory = call Net::M_CustomSkinsDirectory; () -> Str { Str::new(&folder().to_string_lossy()) } }
own_fn! { pub fn HatsDirectory = call Net::M_HatsDirectory; () -> Str { Str::new(&folder().to_string_lossy()) } }

// ---------------------------------------------------------------------------------------------- pictures

fn texture(data: &[u8]) -> Texture2D {
    let t = Texture2D::new_Int32_Int32_TextureFormat_Boolean(2, 2, TextureFormat::ARGB32, true);
    if ImageConversion::LoadImage_Texture2D_Array_Boolean(t, bytes(data), true) { return t; } // without the copy in main memory
    destroy(t);
    Texture2D::NULL
}
own_fn! { pub fn loadTextureFromDisk = call tor::Helpers::M_loadTextureFromDisk; (path: Str) -> Texture2D {
    std::fs::read(path.to_string()).ok().map_or(Texture2D::NULL, |d| texture(&d))
} }
own_fn! { pub fn loadTextureFromResources = call tor::Helpers::M_loadTextureFromResources; (path: Str) -> Texture2D {
    let name = path.to_string();
    let name = name.strip_prefix("TheOtherRoles.Resources.").unwrap_or(&name);
    pictures::bytes_of(name).or_else(|| pictures::bytes_of(&name.replacen('.', "/", 1))).map_or(Texture2D::NULL, |d| texture(&d))
} }
own_fn! { pub fn CreateHatSprite = call Net::M_CreateHatSprite; (file: Str) -> Sprite {
    if file.0.is_null() { return Sprite::NULL; }
    let mut t = loadTextureFromDisk(Str::new(&folder().join(file.to_string()).to_string_lossy()));
    if !t.alive() { t = loadTextureFromResources(file); }
    if !t.alive() { return Sprite::NULL; }
    let (w, h) = (t.width() as f32, t.height() as f32);
    let s = Sprite::Create_Texture2D_Rect_Vector2_Single(t, Rect::new(0.0, 0.0, w, h), Vector2::new(0.53, 0.575), w * 0.375);
    if s.alive() { game::keep(t); game::keep(s); }
    s
} }

// ---------------------------------------------------------------------------------------------- hats

/// What belongs to a hat of ours, by the hat itself: the game asks for it per player and frame, the lists of the original go by name.
#[derive(Clone)]
struct Known { view: HatViewData, more: HatExtension, turns: bool }
static KNOWN: MainCell<RefCell<Option<HashMap<usize, Known>>>> = MainCell::new(RefCell::new(None));
fn view_of(hat: HatData) -> Option<HatViewData> { if hat.0.is_null() { None } else { KNOWN.borrow().as_ref()?.get(&(hat.0 as usize)).map(|k| k.view) } }
fn known(hat: HatData) -> Option<Known> { if hat.0.is_null() { None } else { KNOWN.borrow().as_ref()?.get(&(hat.0 as usize)).cloned() } }

fn asset<T: Typed + Is<UObject>>() -> T { let o = T::from_ptr(ScriptableObject::CreateInstance(il2::obj::type_of::<T>()).ptr()); game::keep(o); o }
own_fn! { pub fn CreateHatBehaviour = call Net::M_CreateHatBehaviour; (ch: CustomHat, testOnly: bool) -> HatData {
    let c = CustomHatBody::of(&ch);
    let main = CreateHatSprite(c.Resource.get());
    if !main.alive() { panic!("{}: file not downloaded yet", c.Name.get()); }
    let (name, view, hat) = (c.Name.get(), asset::<HatViewData>(), asset::<HatData>());
    view.set_MainImage(main);
    view.set_FloorImage(main);
    if !c.BackResource.get().0.is_null() {
        view.set_BackImage(CreateHatSprite(c.BackResource.get()));
        c.Behind.set(true);
    }
    if !c.ClimbResource.get().0.is_null() {
        let climb = CreateHatSprite(c.ClimbResource.get());
        view.set_ClimbImage(climb);
        view.set_LeftClimbImage(climb);
    }
    hat.set_name(name);
    hat.set_displayOrder(99);
    hat.set_ProductId(format!("hat_{}", name.to_string().replace(' ', "_")).as_str());
    hat.set_InFront(!c.Behind.get());
    hat.set_NoBounce(!c.Bounce.get());
    hat.set_ChipOffset(Vector2::new(0.0, 0.2));
    hat.set_Free(true);
    hat.set_ViewDataRef(AssetReference(view.0)); // as the original: not a reference, the pictures themselves. It keeps them alive
    let more = new_extension();
    let e = HatExtensionBody::of(&more);
    let or = |v: &Var<Str>, other: &str| if v.get().0.is_null() { Str::new(other) } else { v.get() };
    e.Author.set(or(&c.Author, "Unknown"));
    e.Package.set(or(&c.Package, "Misc."));
    e.Condition.set(if testOnly { name } else { or(&c.Condition, "none") });
    e.Adaptive.set(c.Adaptive.get());
    e.FlipImage.set(CreateHatSprite(c.FlipResource.get()));
    e.BackFlipImage.set(CreateHatSprite(c.BackFlipResource.get()));
    M::ViewDataCache.get().set(&name, &view);
    if !testOnly { M::ExtensionCache.get().set(&name, &more); }
    let turns = e.FlipImage.get().alive() || e.BackFlipImage.get().alive();
    KNOWN.borrow_mut().get_or_insert_default().insert(hat.0 as usize, Known { view, more, turns });
    hat
} }

/// From the names of the files: `Name_bounce_adaptive.png`, and beside it `_back`, `_climb`, `_flip`, `_back_flip`.
fn by_file_name(files: &[String], from_disk: bool) -> Vec<CustomHat> {
    let mut fronts: Vec<(String, CustomHat)> = Vec::new();
    let mut rest: HashMap<(String, u8), &String> = HashMap::new();
    for file in files {
        let word = if from_disk { file[file.rfind('\\').map_or(0, |i| i + 1)..].split('.').next() } else { file.split('.').nth(3) }.unwrap_or("");
        let mut parts = word.split('_');
        let name = parts.next().unwrap_or("").to_string();
        let has: HashSet<&str> = word.split('_').collect();
        let kind = match (has.contains("back"), has.contains("flip"), has.contains("climb")) { (true, true, _) => 1, (_, _, true) => 2, (true, ..) => 3, (_, true, _) => 4, _ => 0 };
        if kind > 0 { rest.insert((name, kind), file); continue; }
        let h = new_hat();
        let c = CustomHatBody::of(&h);
        c.Resource.set(Str::new(file));
        c.Name.set(Str::new(&name.replace('-', " ")));
        c.Bounce.set(has.contains("bounce"));
        c.Adaptive.set(has.contains("adaptive"));
        c.Behind.set(has.contains("behind"));
        match fronts.iter_mut().find(|f| f.0 == name) { Some(f) => f.1 = h, None => fronts.push((name, h)) }
    }
    for (name, h) in &fronts {
        let c = CustomHatBody::of(h);
        for (kind, to) in [(1, &c.BackFlipResource), (2, &c.ClimbResource), (3, &c.BackResource), (4, &c.FlipResource)] { if let Some(f) = rest.get(&(name.clone(), kind)) { to.set(Str::new(f)); } }
        if !c.BackResource.get().0.is_null() { c.Behind.set(true); }
    }
    fronts.into_iter().map(|f| f.1).collect()
}
own_fn! { pub fn CreateHatDetailsFromFileNames = call Net::M_CreateHatDetailsFromFileNames; (fileNames: Array_Str, fromDisk: bool) -> List_CustomHat {
    List_CustomHat::made(by_file_name(&fileNames.to_vec().iter().map(|f| f.to_string()).collect::<Vec<_>>(), fromDisk))
} }
own_fn! { pub fn loadHorseHats = call Net::M_loadHorseHats; () -> List_CustomHat {
    let mut sorted: Vec<(String, Vec<String>)> = Vec::new();
    for file in pictures::names("HorseHats/") {
        let Some(at) = file.rfind("HorseSpecialHat") else { continue };
        let number = file[at..].get(..17).unwrap_or(&file[at..]).to_string(); // two characters of the number
        match sorted.iter_mut().find(|s| s.0 == number) { Some(s) => s.1.push(file), None => sorted.push((number, vec![file])) }
    }
    List_CustomHat::made(sorted.iter().enumerate().filter_map(|(i, (_, files))| {
        let find = |word: &str| files.iter().find(|f| f.contains(word)).map_or(Str::NULL, |f| Str::new(f));
        let front = files.iter().find(|f| !f.contains("back"))?;
        let h = new_hat();
        let c = CustomHatBody::of(&h);
        c.Name.set(Str::new(&format!("April Hat {i:02}")));
        c.Author.set(Str::new("A Fool"));
        c.Resource.set(Str::new(front));
        c.BackResource.set(find("back"));
        c.Adaptive.set(front.contains("adaptive"));
        c.FlipResource.set(find("flip"));
        c.ClimbResource.set(find("climb"));
        c.Package.set(Str::new("April Fools Hats"));
        Some(h)
    }))
} }

// ---------------------------------------------------------------------------------------------- the list on GitHub

fn clean(file: &str) -> Option<String> { file.ends_with(".png").then(|| file.replace(['\\', '/', '*'], "").replace("..", "")) }
own_fn! { pub fn SanitizeHats = call Net::M_SanitizeHats; (response: SkinsConfigFile) -> List_CustomHat {
    let hats = SkinsConfigFileBody::of(&response).Hats.get();
    for h in hats.to_vec() {
        let c = CustomHatBody::of(&h);
        for f in [&c.Resource, &c.BackResource, &c.ClimbResource, &c.FlipResource, &c.BackFlipResource] {
            if !f.get().0.is_null() { let was = f.get().to_string(); match clean(&was) { Some(n) if n == was => {} Some(n) => f.set(Str::new(&n)), None => f.set(Str::NULL) } }
        }
    }
    hats
} }
/// The files of these hats, each with its checksum.
fn files_of(hats: &List_CustomHat) -> Vec<(String, Option<String>)> {
    let text = |v: &Var<Str>| if v.get().0.is_null() { None } else { Some(v.get().to_string()) };
    hats.to_vec().iter().flat_map(|h| {
        let c = CustomHatBody::of(h);
        [(&c.Resource, &c.ResHashA), (&c.BackResource, &c.ResHashB), (&c.ClimbResource, &c.ResHashC), (&c.FlipResource, &c.ResHashF), (&c.BackFlipResource, &c.ResHashBf)].map(|(f, sum)| text(f).map(|f| (f, text(sum))))
    }).flatten().collect()
}
fn outdated(folder: &Path, file: &str, sum: &Option<String>) -> bool {
    let Some(sum) = sum else { return true };
    std::fs::read(folder.join(file)).map_or(true, |d| kit::hex(&md5(&d)) != *sum)
}
/// The answer that was read in the background, for the one call that follows.
static CHECKED: MainCell<RefCell<Option<Vec<String>>>> = MainCell::new(RefCell::new(None));
own_fn! { pub fn GenerateDownloadList = call Net::M_GenerateDownloadList; (hats: List_CustomHat) -> List_Str {
    let files = CHECKED.take().unwrap_or_else(|| { let to = folder(); files_of(&hats).into_iter().filter(|(f, sum)| outdated(&to, f, sum)).map(|f| f.0).collect() });
    List_Str::made(files.iter().map(|f| Str::new(f)))
} }

/// The list, as the reader of the original takes it: a comma may stand after the last entry.
fn list_of(text: &str) -> Result<Vec<CustomHat>, String> {
    let mut plain = String::with_capacity(text.len());
    let (mut quoted, mut escaped) = (false, false);
    for c in text.chars() {
        if !quoted && matches!(c, '}' | ']') { let end = plain.trim_end().len(); if plain[..end].ends_with(',') { plain.truncate(end - 1); } }
        plain.push(c);
        if escaped { escaped = false } else if quoted && c == '\\' { escaped = true } else if c == '"' { quoted = !quoted }
    }
    let all = kit::Json::parse(&plain)?;
    Ok(all["hats"].list().iter().map(|j| {
        let h = new_hat();
        let c = CustomHatBody::of(&h);
        for (name, to) in [("author", &c.Author), ("name", &c.Name), ("package", &c.Package), ("condition", &c.Condition), ("resource", &c.Resource), ("backresource", &c.BackResource), ("climbresource", &c.ClimbResource),
            ("flipresource", &c.FlipResource), ("backflipresource", &c.BackFlipResource), ("reshasha", &c.ResHashA), ("reshashb", &c.ResHashB), ("reshashc", &c.ResHashC), ("reshashf", &c.ResHashF), ("reshashbf", &c.ResHashBf)] {
            if let Some(t) = j[name].text() { to.set(Str::new(t)); }
        }
        for (name, to) in [("bounce", &c.Bounce), ("adaptive", &c.Adaptive), ("behind", &c.Behind)] { to.set(j[name].bool()); }
        h
    }).collect())
}
fn escape(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn get(url: &str) -> Result<Vec<u8>, String> {
    let once = || kit::http::get(url, "TheOtherRoles").and_then(|r| if r.ok() { Ok(r.body) } else { Err(format!("status {}", r.status)) });
    once().or_else(|_| once())
}
/// Four at a time; written beside the file first, so that nobody reads half a picture.
fn download(folder: &Path, files: &[String]) -> Vec<String> {
    let (next, failed) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()));
    let one = |f: &String| -> Result<(), String> {
        let data = get(&format!("{REPOSITORY}/hats/{}", escape(f)))?;
        let (to, part) = (folder.join(f), folder.join(format!("{f}.part")));
        std::fs::write(&part, data).and_then(|()| std::fs::rename(&part, &to)).map_err(|e| e.to_string())
    };
    std::thread::scope(|s| for _ in 0..4.min(files.len()) {
        s.spawn(|| while let Some(f) = files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { if let Err(e) = one(f) { failed.lock().unwrap().push(format!("{f}: {e}")); } });
    });
    failed.into_inner().unwrap()
}
async fn fetch() -> Result<(), String> {
    let text = kit::work(|| get(&format!("{REPOSITORY}/CustomHats.json"))).await??;
    let to = folder();
    std::fs::create_dir_all(to.join("Test")).map_err(|e| e.to_string())?;
    let file = new_file();
    SkinsConfigFileBody::of(&file).Hats.set(List_CustomHat::made(list_of(String::from_utf8_lossy(&text).trim_start_matches('\u{feff}'))?));
    let all = M::UnregisteredHats.get();
    for h in SanitizeHats(file).to_vec() { all.add(&h); }
    let (files, folder) = (files_of(&all), to.clone());
    let old = kit::work(move || files.into_iter().filter(|(f, sum)| outdated(&folder, f, sum)).map(|f| f.0).collect::<Vec<_>>()).await?;
    *CHECKED.borrow_mut() = Some(old);
    let wanted: Vec<String> = GenerateDownloadList(all.clone()).to_vec().iter().map(|f| f.to_string()).collect();
    CHECKED.take();
    if tor::EventUtility::isEnabled() { for h in loadHorseHats().to_vec() { all.add(&h); } }
    il2::info!("I'll download {} hat files", wanted.len());
    for f in kit::work(move || download(&to, &wanted)).await? { il2::warning!("hat {f}"); }
    Ok(())
}
static LOADING: MainCell<Cell<bool>> = MainCell::new(Cell::new(false));
own_fn! { pub fn LoadHats = call Net::M_LoadHats; () {
    if LOADING.replace(true) { return; }
    il2::task::spawn(async { if let Err(e) = fetch().await { il2::error!("hats: {e}"); } LOADING.set(false); });
} }

own_fn! { pub fn GetHatByIdPrefix = call tor::HatManagerPatches::M_GetHatByIdPrefix; (manager: HatManager) {
    static AGAIN: MainCell<Cell<f32>> = MainCell::new(Cell::new(0.0)); // files that are not there yet are looked for once a second
    let waiting = M::UnregisteredHats.get();
    if P::isRunning.get() || waiting.len() == 0 || engine::real_time() < AGAIN.get() { return; }
    P::isRunning.set(true);
    let mut new = Vec::new();
    for h in waiting.to_vec() { if let Ok(made) = guard(|| CreateHatBehaviour(h.clone(), false)) { if made.alive() { new.push(made); waiting.remove(&h); } } }
    if !new.is_empty() { manager.set_allHats(Arr::refs(&[manager.allHats().slice(), &new].concat())); }
    AGAIN.set(engine::real_time() + 1.0);
} }
own_fn! { pub fn GetHatByIdPostfix = call tor::HatManagerPatches::M_GetHatByIdPostfix; () { P::isRunning.set(false); } }
patch! { BY_ID = HatManager::M_GetHatById, (this: HatManager, id: Str) -> (hat: HatData); prefix { GetHatByIdPrefix(this); Run } postfix { GetHatByIdPostfix(); } }
patch! { FROM_CACHE = CosmeticsCache::M_GetHat, (this: CosmeticsCache, id: Str) -> (view: HatViewData); prefix {
    match M::ViewDataCache.get().get(&id) { Some(v) => { view = v; Skip } None => Run }
} }

// ---------------------------------------------------------------------------------------------- on a head

/// In freeplay: the first hat in `TheOtherHats/Test`, for people who draw hats. Made again when a file there changes.
fn test_hat() -> Option<HatData> {
    type Files = Vec<(String, Option<SystemTime>)>;
    static LAST: MainCell<RefCell<Files>> = MainCell::new(RefCell::new(Vec::new()));
    static HAT: MainCell<Held<HatData>> = MainCell::new(Held::new(HatData::NULL));
    if !TutorialManager::InstanceExists() { return None; }
    let mut files: Files = std::fs::read_dir(folder().join("Test")).ok()?.flatten().filter(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
        .map(|f| (f.path().to_string_lossy().into_owned(), f.metadata().ok().and_then(|m| m.modified().ok()))).collect();
    if files.is_empty() { return None; }
    files.sort();
    if *LAST.borrow() != files {
        let hat = by_file_name(&files.iter().map(|f| f.0.clone()).collect::<Vec<_>>(), true).into_iter().next()?;
        *LAST.borrow_mut() = files;
        HAT.set(guard(|| CreateHatBehaviour(hat, true)).unwrap_or_else(|e| { il2::warning!("Unable to create test hat \n{e}"); HatData::NULL }));
    }
    HAT.get().live()
}
fn put_on(this: HatParent, color: i32) {
    this.set_viewAsset(Obj::NULL);
    this.PopulateFromViewData();
    this.SetMaterialColor(color);
}
patch! { WEAR = HatParent::M_SetHat, (this: HatParent, color: i32); prefix {
    if let Some(h) = test_hat() { this.set_Hat(h); }
    if view_of(this.Hat()).is_none() { return Run; }
    put_on(this, color);
    Skip
} }
patch! { WEAR_THIS = HatParent::M_SetHat_HatData_Int32, (this: HatParent, hat: HatData, color: i32); prefix {
    let Some(h) = test_hat() else { return Run };
    this.set_Hat(h);
    put_on(this, color);
    Skip
} }
patch! { IDLE = HatParent::M_SetIdleAnim, (this: HatParent, color: i32); prefix {
    if !this.Hat().alive() { return Skip; }
    if view_of(this.Hat()).is_none() { return Run; }
    put_on(this, color);
    Skip
} }
patch! { MATERIAL = HatParent::M_UpdateMaterial, (this: HatParent); prefix {
    let Some(k) = known(this.Hat()) else { return Run };
    let (m, of) = (HatManager::Instance(), this.matProperties());
    let material = if HatExtensionBody::of(&k.more).Adaptive.get() { m.PlayerMaterial() } else { m.DefaultShader() };
    let mask = match of.MaskType { PlayerMaterial_MaskType::ScrollingUI => SpriteMaskInteraction::VisibleInsideMask, PlayerMaterial_MaskType::Exile => SpriteMaskInteraction::VisibleOutsideMask, _ => SpriteMaskInteraction::None };
    for layer in [this.FrontLayer(), this.BackLayer()].into_iter().filter(|l| l.alive()) {
        layer.set_sharedMaterial(material);
        PlayerMaterial::SetColors(of.ColorId, layer);
        layer.material().SetInt_Int32_Int32(PlayerMaterial::MaskLayer(), of.MaskLayer);
        layer.set_maskInteraction(mask);
        if of.MaskLayer <= 0 { PlayerMaterial::SetMaskLayerBasedOnLocalPlayer(layer, of.IsLocalPlayer); }
    }
    Skip
} }
fn sync_of(this: HatParent) -> SpriteAnimNodeSync { if this.SpriteSyncNode().alive() { this.SpriteSyncNode() } else { this.get::<SpriteAnimNodeSync>() } }
patch! { LATE = HatParent::M_LateUpdate, (this: HatParent); prefix {
    if !this.Parent().alive() || !this.Hat().alive() { return Skip; }
    let Some(v) = view_of(this.Hat()) else { return Run };
    let (front, now, left) = (this.FrontLayer(), this.FrontLayer().sprite(), |a: Sprite, b: Sprite| if this.Parent().flipX() { a } else { b });
    if now != v.ClimbImage() && now != v.FloorImage() {
        let (back, turned) = (v.BackImage().alive(), v.LeftMainImage().alive());
        if (this.Hat().InFront() || back) && turned { front.set_sprite(left(v.LeftMainImage(), v.MainImage())); }
        if back && v.LeftBackImage().alive() { this.BackLayer().set_sprite(left(v.LeftBackImage(), v.BackImage())); }
        else if !back && !this.Hat().InFront() && turned { this.BackLayer().set_sprite(left(v.LeftMainImage(), v.MainImage())); }
    } else if now == v.ClimbImage() || now == v.LeftClimbImage() {
        if let Some(s) = sync_of(this).live() { s.set_NodeId(0); }
    }
    Skip
} }
patch! { FLOOR = HatParent::M_SetFloorAnim, (this: HatParent); prefix {
    let Some(v) = view_of(this.Hat()) else { return Run };
    alone(this, v.FloorImage());
    Skip
} }
fn alone(this: HatParent, picture: Sprite) {
    this.BackLayer().set_enabled(false);
    this.FrontLayer().set_enabled(true);
    this.FrontLayer().set_sprite(picture);
}
/// `options.ShowForClimb`: a struct in the hat, which the bindings do not have.
fn shown_for_climb(this: HatParent) -> bool {
    static AT: MainCell<Cell<usize>> = MainCell::new(Cell::new(0));
    if AT.get() == 0 {
        const HEAD: usize = 8; // of an object, the fields of a struct count from there too
        let own = Obj(this.0).class();
        let options = unsafe { il2::api::class_from_type(*(il2::api::class_get_field_from_name(own, "options\0".as_ptr()) as *const il2::api::Ptr).add(1)) }; // FieldInfo: name, type
        AT.set(field_offset(own, "options\0") + field_offset(options, "ShowForClimb\0") - HEAD);
    }
    unsafe { *(this.0 as *const u8).add(AT.get()) != 0 }
}
patch! { CLIMB = HatParent::M_SetClimbAnim, (this: HatParent); prefix {
    let Some(v) = view_of(this.Hat()) else { return Run };
    if shown_for_climb(this) { alone(this, v.ClimbImage()); }
    Skip
} }
patch! { POPULATE = HatParent::M_PopulateFromViewData, (this: HatParent); prefix {
    let Some(v) = view_of(this.Hat()) else { return Run };
    this.UpdateMaterial();
    let (hat, front, back) = (this.Hat(), this.FrontLayer(), this.BackLayer());
    if let Some(s) = sync_of(this).live() { s.set_NodeId(hat.NoBounce() as i32); }
    if hat.InFront() { alone(this, v.MainImage()); }
    else {
        let two = v.BackImage().alive();
        back.set_enabled(true);
        front.set_enabled(two);
        back.set_sprite(if two { v.BackImage() } else { v.MainImage() });
        front.set_sprite(if two { v.MainImage() } else { Sprite::NULL });
    }
    if this.HideHat() {
        front.set_enabled(false);
        back.set_enabled(false);
    }
    Skip
} }
patch! { WALK = PlayerPhysics::M_HandleAnimation, (this: PlayerPhysics, dead: bool); postfix {
    let hat = this.myPlayer().cosmetics().hat();
    if !hat.alive() { return; }
    let Some(k) = known(hat.Hat()).filter(|k| k.turns) else { return };
    let (now, group) = (this.Animations().Animator().GetCurrentAnimation(), this.Animations().group());
    if now == group.ClimbUpAnim() || now == group.ClimbDownAnim() { return; }
    let e = HatExtensionBody::of(&k.more);
    for (layer, turned, normal) in [(hat.FrontLayer(), e.FlipImage.get(), k.view.MainImage()), (hat.BackLayer(), e.BackFlipImage.get(), k.view.BackImage())] {
        if turned.alive() { layer.set_sprite(if this.FlipX() { turned } else { normal }); }
    }
} }

// ---------------------------------------------------------------------------------------------- the wardrobe

#[link(name = "kernel32")]
unsafe extern "system" { fn CompareStringEx(locale: *const u16, flags: u32, a: *const u16, a_len: i32, b: *const u16, b_len: i32, version: usize, reserved: usize, param: isize) -> i32; }
/// The order of names in the language of the player.
fn by_language(a: &[u16], b: &[u16]) -> std::cmp::Ordering {
    match unsafe { CompareStringEx(core::ptr::null(), 0, a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32, 0, 0, 0) } { 1 => std::cmp::Ordering::Less, 3 => std::cmp::Ordering::Greater, _ => std::cmp::Ordering::Equal }
}
patch! { TAB = HatsTab::M_OnEnable, (this: HatsTab); prefix {
    let inner = this.scroller().Inner();
    for i in 0..inner.childCount() { destroy(inner.GetChild(i).gameObject()); }
    this.ColorChips().clear();
    let mut packages: Vec<(String, Vec<(HatData, Option<HatExtension>)>)> = Vec::new();
    for hat in HatManager::Instance().GetUnlockedHats().iter() {
        let more = known(hat).map(|k| k.more);
        let package = more.as_ref().map_or(INNERSLOTH.into(), |e| HatExtensionBody::of(e).Package.get().to_string());
        match packages.iter_mut().find(|p| p.0 == package) { Some(p) => p.1.push((hat, more)), None => packages.push((package, vec![(hat, more)])) }
    }
    packages.sort_by_key(|p| match p.0.as_str() { INNERSLOTH => 1000, DEVELOPER => 0, _ => 500 });
    let template = GameObject::Find("HatsGroup").transform().FindChild("Text").get::<TextMeshPro>();
    d::HatsTabPatches::textTemplate.set(template);
    let (mut texts, mut y) = (Vec::new(), this.YStart());
    for (name, mut hats) in packages {
        if name != INNERSLOTH { hats.sort_by(|a, b| by_language(a.0.name().units(), b.0.name().units())); }
        y = package(this, &hats, name, y, template, &mut texts);
    }
    this.scroller().ContentYBounds().set_max(-(y + 4.1));
    lerp(this, 0.1, move |_| for (l, text) in &texts { if l.alive() { say(*l, text); } }); // the translation of the copied label comes later
    Skip
} }
fn package(tab: HatsTab, hats: &[(HatData, Option<HatExtension>)], name: String, start: f32, template: TextMeshPro, texts: &mut Vec<(TextMeshPro, String)>) -> f32 {
    let (inner, per_row, row) = (tab.scroller().Inner(), tab.NumPerRow(), if name == INNERSLOTH { 1.0 } else { 1.5 } * tab.YOffset());
    let mut offset = start;
    if template.alive() {
        let title = instantiate(template, inner);
        title.transform().set_localPosition(Vector3::new(2.25, start, -1.0));
        title.transform().set_localScale(Vector3::new(1.5, 1.5, 1.5));
        title.set_fontSize(title.fontSize() * 0.5);
        title.set_enableAutoSizing(false);
        texts.push((title, name));
        offset -= 0.8 * tab.YOffset();
    }
    let color = if tab.HasLocalPlayer() { me().Data().DefaultOutfit().ColorId() } else { DataManager::Player().Customization().Color() as i32 };
    let keyboard = ActiveInputManager::currentControlType() == ActiveInputManager_InputType::Keyboard;
    for (i, (hat, more)) in hats.iter().enumerate() {
        let (hat, i) = (*hat, i as i32);
        let at = Vector3::new(tab.XRange().Lerp((i % per_row) as f32 / (per_row as f32 - 1.0)), offset - (i / per_row) as f32 * row, -1.0);
        let chip = instantiate(tab.ColorTabPrefab(), inner);
        let (b, head) = (chip.Button(), chip.Inner());
        let choose = unity_action(move || tab.SelectHat(hat));
        if keyboard {
            b.OnMouseOver().AddListener(choose);
            b.OnMouseOut().AddListener(unity_action(move || tab.SelectHat(HatManager::Instance().GetHatById(DataManager::Player().Customization().Hat()))));
            b.OnClick().AddListener(unity_action(move || tab.ClickEquip()));
        } else { b.OnClick().AddListener(choose); }
        b.set_ClickMask(tab.scroller().Hitbox());
        head.SetMaskType(PlayerMaterial_MaskType::SimpleUI);
        tab.UpdateMaterials(head.FrontLayer(), hat);
        if let Some(e) = more {
            let down = Vector3::new(0.0, -0.243, 0.0);
            if let Some(t) = chip.transform().FindChild("Background").live() {
                t.set_localPosition(down);
                t.set_localScale(Vector3::new(t.localScale().x, 0.8, t.localScale().y));
            }
            if let Some(t) = chip.transform().FindChild("ForeGround").live() { t.set_localPosition(down); }
            if template.alive() {
                let l = instantiate(template, chip.transform());
                l.transform().set_localPosition(Vector3::new(0.0, -0.65, -1.0));
                l.set_alignment(TextAlignmentOptions::Center);
                l.transform().set_localScale(Vector3::new(0.65, 0.65, 0.65));
                texts.push((l, format!("{}\nby {}", hat.name(), HatExtensionBody::of(e).Author.get())));
            }
        }
        chip.transform().set_localPosition(at);
        head.SetHat_HatData_Int32(hat, color);
        head.transform().set_localPosition(hat.ChipOffset().into());
        chip.set_Tag(Obj(hat.0));
        chip.SelectionHighlight().gameObject().SetActive(false);
        tab.ColorChips().add(chip);
    }
    offset - ((hats.len() as i32 - 1) / per_row) as f32 * row - 1.75
}

/// For the checksums in the list, nothing else.
fn md5(data: &[u8]) -> [u8; 16] {
    const TURN: [[u32; 4]; 4] = [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    static K: std::sync::LazyLock<[u32; 64]> = std::sync::LazyLock::new(|| core::array::from_fn(|i| (((i + 1) as f64).sin().abs() * 4294967296.0) as u32));
    let k = &*K;
    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476];
    let mut block = |b: &[u8]| {
        let w: [u32; 16] = core::array::from_fn(|i| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()));
        let [mut a, mut b, mut c, mut d] = h;
        for i in 0..64 {
            let (f, g) = match i / 16 { 0 => (b & c | !b & d, i), 1 => (d & b | !d & c, 5 * i + 1), 2 => (b ^ c ^ d, 3 * i + 5), _ => (c ^ (b | !d), 7 * i) };
            let t = a.wrapping_add(f).wrapping_add(k[i]).wrapping_add(w[g % 16]).rotate_left(TURN[i / 16][i % 4]).wrapping_add(b);
            (a, d, c, b) = (d, c, b, t);
        }
        for (h, v) in h.iter_mut().zip([a, b, c, d]) { *h = h.wrapping_add(v); }
    };
    let whole = data.len() / 64 * 64;
    data[..whole].chunks_exact(64).for_each(&mut block);
    let mut end = data[whole..].to_vec();
    end.push(0x80);
    while end.len() % 64 != 56 { end.push(0); }
    end.extend((data.len() as u64 * 8).to_le_bytes());
    end.chunks_exact(64).for_each(&mut block);
    let mut out = [0; 16];
    for (o, v) in out.chunks_mut(4).zip(h) { o.copy_from_slice(&v.to_le_bytes()); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checksums() {
        let hex = |d: &[u8]| kit::hex(&md5(d));
        assert_eq!(hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(hex(b"12345678901234567890123456789012345678901234567890123456789012345678901234567890"), "57edf4a22be3c955ac49da2e2107b67a");
    }
    #[test]
    fn names() {
        assert_eq!(clean("a/b\\..c.png").as_deref(), Some("abc.png"));
        assert_eq!(clean("a.exe"), None);
        assert_eq!(escape("a b.png"), "a%20b.png");
        assert_eq!(by_language(&"b".encode_utf16().collect::<Vec<_>>(), &"C".encode_utf16().collect::<Vec<_>>()), std::cmp::Ordering::Less);
    }
}
