//! SoundEffectsManager.cs: the sounds of the roles, out of one asset bundle.
use d::SoundEffectsManager::soundEffects;
use d::TORMapOptions::enableSoundEffects;
use tor::SoundEffectsManager as Net;
use tor_rules::prelude::*;

own_fn! { pub fn Load = call Net::M_Load; () {
    soundEffects.set(new());
    let Some(b) = pictures::bytes_of("SoundEffects/toraudio") else { return };
    let bundle = AssetBundle::LoadFromMemory(bytes(&b));
    for name in bundle.GetAllAssetNames().iter() {
        let clip = AudioClip(bundle.LoadAsset(name, il2::obj::type_of::<AudioClip>()).0);
        keep(clip);
        soundEffects.get().set(&name, &clip);
    }
    bundle.Unload(false);
} }
own_fn! { pub fn get = call Net::M_get; (path: Str) -> AudioClip {
    // Convenience: As as SoundEffects are stored in the same folder, allow using just the name as well
    let name = path.to_string();
    let path = if name.contains("assets") { path } else { Str::new(&format!("assets/audio/{}.ogg", name.to_lowercase())) };
    soundEffects.get().get(&path).unwrap_or(AudioClip::NULL)
} }
/// The one that is there: asking for `Instance` makes an empty one.
fn manager() -> Option<SoundManager> { SoundManager::instance().live() }
own_fn! { pub fn play = call Net::M_play; (path: Str, volume: f32, loop_: bool, musicChannel: bool) -> AudioSource {
    if !enableSoundEffects.get() { return AudioSource::NULL; }
    let clip = get(path);
    stop(path);
    let (true, true, Some(m)) = (Constants::ShouldPlaySfx(), clip.alive(), manager()) else { return AudioSource::NULL };
    let source = m.PlaySound(clip, false, volume, if musicChannel { m.MusicChannel() } else { AudioMixerGroup::NULL });
    source.set_loop(loop_);
    source
} }
own_fn! { pub fn playAtPosition = call Net::M_playAtPosition; (path: Str, position: Vector2, maxDuration: f32, range: f32, loop_: bool) {
    if !enableSoundEffects.get() || !Constants::ShouldPlaySfx() { return; }
    let clip = get(path);
    let (true, Some(m)) = (clip.alive(), manager()) else { return };
    let source = m.PlaySound(clip, false, 1.0, AudioMixerGroup::NULL);
    if !source.alive() { return; }
    source.set_loop(loop_);
    lerp(HudManager::Instance(), maxDuration, move |p| {
        if !source.alive() { return; }
        if p == 1.0 && source.isPlaying() {
            source.Stop();
            UObject::Destroy(source);
        }
        let away = Vector2::distance(position, me().GetTruePosition());
        source.set_volume(if away < range { 1.0 - away / range } else { 0.0 });
    });
} }
own_fn! { pub fn stop = call Net::M_stop; (path: Str) {
    let clip = get(path);
    if let (true, Some(m)) = (clip.alive(), manager()) { step!("stop a sound", m.StopSound(clip)); }
} }
own_fn! { pub fn stopAll = call Net::M_stopAll; () {
    if soundEffects.get().is_null() { return; }
    for (path, _) in soundEffects.get().to_vec() { stop(path); }
} }
