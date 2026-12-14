//! Songs saved to disk: the audio as YouTube serves it, at the best quality the account
//! gets, tagged with title, artists, album and cover, in the downloads folder. AAC in an
//! .m4a, or Opus in an .opus (Ogg) as the setting says. A downloaded song plays from its
//! file, so it works offline.
//!
//! `downloads.json` in the data dir maps video ids to their files; a file that was
//! moved or deleted just stops counting as downloaded. A downloaded song's lyrics are
//! kept in the data dir's `lyrics` folder, every source's, so they show offline too.
//! The file's own lyrics tag, for other players, has the source the listener goes by
//! for that song: timed (LRC) when it has timing, unless the setting says otherwise.
//!
//! With `per_list` on, an album's or playlist's own download puts its songs in a folder
//! of their own under the downloads folder. A song is saved once: one downloaded already
//! (loose, or in another list's folder) stays where it is. With `per_artist` on too, an
//! album's folder goes in one named after its artist.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use serde::{Deserialize, Serialize};

use crate::lyrics::{LyricsSet, Provider};
use crate::model::Track;
use crate::stream::Shared;

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    path: PathBuf,
    duration_ms: u64,
    loudness_db: Option<f32>,
    /// A song version: the music video it was downloaded for, and the song, so that
    /// video plays it from this file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stands_for: Option<String>,
    /// More music videos this file is the song version of.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    videos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    song: Option<Track>,
    /// The song as listed when it was downloaded, for Library › Downloads. Files from
    /// before it was kept are read from their tags instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    track: Option<Track>,
    /// The album or playlist whose folder it was saved in (`ListFolder::id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    list: Option<String>,
    /// Output audio format chosen when saved (defaults to `M4a` for legacy entries).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    format: Option<crate::convert::DownloadFormat>,
    /// The playlists kept downloaded (Liked Music too) it's on disk for, when none of it
    /// was the listener's asking. Empty: downloaded by hand, or before this was kept, and
    /// only ever deleted by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    kept_for: Vec<String>,
}

impl Entry {
    /// Whether it's the song version of the music video `video_id`.
    fn stands_for(&self, video_id: &str) -> bool {
        self.stands_for.as_deref() == Some(video_id) || self.videos.iter().any(|v| v == video_id)
    }
}

/// An album or playlist whose songs go in a folder of their own: its id, the name its
/// folder takes, and the artist whose folder that one goes in (none: the downloads
/// folder itself).
#[derive(Clone, Debug, PartialEq)]
pub struct ListFolder {
    pub id: String,
    pub name: String,
    pub artist: Option<String>,
}

impl ListFolder {
    /// The folder of the album (`album`) or playlist `id`, titled `title`, of `tracks`.
    /// `by_artist` (the setting): an album with an artist on all its songs goes in that
    /// artist's folder, under its title alone.
    pub fn of(id: &str, title: &str, album: bool, tracks: &[Track], by_artist: bool) -> Self {
        let artist = if album && by_artist { list_artist(tracks) } else { None };
        let name = if artist.is_some() { title.to_owned() } else { list_name(title, album, tracks) };
        Self { id: id.to_owned(), name, artist: artist.map(str::to_owned) }
    }
}

struct State {
    index: HashMap<String, Entry>,
    /// Where the index is saved (the data dir's downloads.json).
    file: PathBuf,
    folder: PathBuf,
    /// Albums and playlists get a folder each (the setting).
    per_list: bool,
    /// Albums' folders go in one for their artist (the setting).
    per_artist: bool,
    /// What goes in a file's lyrics tag (the setting).
    file_lyrics: FileLyrics,
    /// User's default audio format and quality for downloads (the Settings > Downloads choice).
    default_spec: crate::convert::DownloadSpec,
    /// User's file naming, subfolder hierarchy, and lyrics embedding/export preferences.
    org: FileOrganization,
    /// Songs whose file wasn't there when last looked for. They stay in the index: a
    /// folder on a drive that's away has them back when it's back.
    gone: HashSet<String>,
    /// The songs saved this session, in the order they were: Library › Downloads takes
    /// on the new ones (`saved_since`) without looking at every file again.
    saved: Vec<String>,
    /// The music videos the files are song versions of, with the songs that stand in for
    /// them: rows look a music video up each frame without going through every download.
    by_video: HashMap<String, Vec<String>>,
}

impl State {
    /// Work out `by_video` again, after the index changed.
    fn relink(&mut self) {
        self.by_video.clear();
        for (id, e) in &self.index {
            for v in e.stands_for.iter().chain(&e.videos) {
                self.by_video.entry(v.clone()).or_default().push(id.clone());
            }
        }
    }
}

static STATE: LazyLock<RwLock<State>> = LazyLock::new(|| {
    RwLock::new(State {
        index: HashMap::new(),
        file: PathBuf::new(),
        folder: default_folder(),
        per_list: false,
        per_artist: false,
        file_lyrics: FileLyrics::Synced,
        default_spec: crate::convert::DownloadSpec::default(),
        org: FileOrganization::default(),
        gone: HashSet::new(),
        saved: Vec::new(),
        by_video: HashMap::new(),
    })
});

/// How downloaded files are organized under `Music/TiyaMusic`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum SubfolderMode {
    Artist,
    #[default]
    ArtistAlbum,
    Album,
    Main,
}

impl SubfolderMode {
    pub const ALL: [Self; 4] = [Self::ArtistAlbum, Self::Artist, Self::Album, Self::Main];

    pub fn key(self) -> &'static str {
        match self {
            Self::Artist => "artist",
            Self::ArtistAlbum => "artist_album",
            Self::Album => "album",
            Self::Main => "main",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|m| m.key() == key)
            .unwrap_or_default()
    }
}

/// Separate exported lyrics file format when `save_separate_lyrics` is enabled.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum SeparateLyricsFormat {
    #[default]
    Lrc,
    Txt,
}

impl SeparateLyricsFormat {
    pub const ALL: [Self; 2] = [Self::Lrc, Self::Txt];

    pub fn key(self) -> &'static str {
        match self {
            Self::Lrc => "lrc",
            Self::Txt => "txt",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|m| m.key() == key)
            .unwrap_or_default()
    }
}

/// Persistent settings for Settings › Downloads › File Organization.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FileOrganization {
    pub organize_subfolders: bool,
    pub subfolder_mode: SubfolderMode,
    pub include_track_number: bool,
    pub include_album_name: bool,
    pub include_artist_name: bool,
    pub embed_lyrics: bool,
    pub save_separate_lyrics: bool,
    pub separate_lyrics_format: SeparateLyricsFormat,
}

impl Default for FileOrganization {
    fn default() -> Self {
        Self {
            organize_subfolders: false,
            subfolder_mode: SubfolderMode::ArtistAlbum,
            include_track_number: false,
            include_album_name: false,
            include_artist_name: true,
            embed_lyrics: true,
            save_separate_lyrics: false,
            separate_lyrics_format: SeparateLyricsFormat::Lrc,
        }
    }
}

/// Music\TiyaMusic.
pub fn default_folder() -> PathBuf {
    let base = directories::UserDirs::new()
        .and_then(|u| {
            u.audio_dir()
                .map(Path::to_path_buf)
                .or_else(|| Some(u.home_dir().join("Music")))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("TiyaMusic")
}

/// What a downloaded file's lyrics tag holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileLyrics {
    /// Timed lyrics as LRC, where the source has timing; plain words where it doesn't.
    Synced,
    Plain,
    Off,
}

impl FileLyrics {
    pub const ALL: [Self; 3] = [Self::Synced, Self::Plain, Self::Off];

    pub fn key(self) -> &'static str {
        match self {
            Self::Synced => "synced",
            Self::Plain => "plain",
            Self::Off => "off",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|m| m.key() == key)
            .unwrap_or(Self::Synced)
    }
}

/// The format songs are downloaded in.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileFormat {
    /// AAC in an .m4a, which nearly every player plays.
    Aac,
    /// Opus in an .opus (Ogg): YouTube's best stream for most songs.
    Opus,
}

#[allow(dead_code)]
impl FileFormat {
    pub const ALL: [Self; 2] = [Self::Aac, Self::Opus];

    pub fn key(self) -> &'static str {
        match self {
            Self::Aac => "aac",
            Self::Opus => "opus",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL.into_iter().find(|f| f.key() == key).unwrap_or(Self::Aac)
    }
}

/// Load the index; `folder` is the saved setting (empty for the default), `per_list` the
/// folder-per-list one, `file_lyrics` the lyrics-in-the-file one.
pub fn init(data_dir: &Path, folder: &str, per_list: bool, file_lyrics: FileLyrics) {
    let file = data_dir.join("downloads.json");
    let index = match std::fs::read(&file) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            // Kept aside: the next save would overwrite the only record of these songs.
            log::warn!("downloads index unreadable, starting a new one: {e}");
            let _ = std::fs::rename(&file, file.with_extension("json.bad"));
            HashMap::new()
        }),
        Err(_) => HashMap::new(),
    };
    let mut st = STATE.write().unwrap();
    st.index = index;
    st.relink();
    st.file = file;
    st.folder = if folder.is_empty() {
        default_folder()
    } else {
        PathBuf::from(folder)
    };
    st.per_list = per_list;
    st.file_lyrics = file_lyrics;
    drop(st);
    // Which files are gone: disk work, off the UI thread.
    std::thread::spawn(|| {
        let (entries, since) = {
            let st = STATE.read().unwrap();
            (
                st.index
                    .iter()
                    .map(|(id, e)| (id.clone(), e.path.clone()))
                    .collect::<Vec<_>>(),
                st.saved.len(),
            )
        };
        let mut paths: Vec<PathBuf> = entries.iter().map(|(_, p)| p.clone()).collect();
        set_gone(
            entries.into_iter().filter(|(_, p)| !p.is_file()).collect(),
            since,
        );
        paths.sort();
        paths.dedup();
        unfragment_all(paths);
    });
}

/// One write to a downloaded file at a time: a lyrics retag, a save replacing it, or its
/// layout fixed.
static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Lay out plain the .m4a files that are fragmented as YouTube sends them (saved before
/// they were laid out on download), which Windows' own player can't play. The audio and
/// tags stay, and so does when the file was last changed, which the library sorts by.
fn unfragment_all(paths: Vec<PathBuf>) {
    let mut fixed = 0;
    for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "m4a")) {
        let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        if !crate::m4a::is_fragmented(path).unwrap_or(false) {
            continue;
        }
        let part = path.with_extension("m4a.plain.part");
        let done = (|| -> anyhow::Result<Option<&str>> {
            let was = |m: std::fs::Metadata| anyhow::Ok((m.len(), m.modified()?));
            let before = was(std::fs::metadata(path)?)?;
            let data = std::fs::read(path)?;
            let Some(plain) = crate::m4a::unfragment(&data) else { return Ok(Some("laid out unlike YouTube's")) };
            std::fs::write(&part, plain)?;
            std::fs::File::options().write(true).open(&part)?.set_modified(before.1)?;
            // Another program (a tag editor) changed it meanwhile: its change stays.
            if was(std::fs::metadata(path)?)? != before {
                std::fs::remove_file(&part)?;
                return Ok(Some("changed meanwhile"));
            }
            std::fs::rename(&part, path)?;
            Ok(None)
        })();
        match done {
            Ok(None) => fixed += 1,
            Ok(Some(why)) => log::warn!("{}: fragmented, but {why}; left as it is", path.display()),
            Err(e) => {
                let _ = std::fs::remove_file(&part);
                log::warn!("couldn't lay out {} plain: {e:#}", path.display());
            }
        }
    }
    if fixed > 0 {
        log::info!("laid out {fixed} downloaded songs plain, for players that need it");
    }
}

/// Remember these songs' files as gone, from a look begun when `since` songs had been
/// saved this session: not one saved again meanwhile. No disk work here, with the lock
/// held that every row's mark reads.
fn set_gone(missing: Vec<(String, PathBuf)>, since: usize) {
    let mut st = STATE.write().unwrap();
    let saved_since = st.saved.get(since..).unwrap_or_default();
    let gone = missing
        .into_iter()
        .filter(|(id, p)| {
            !saved_since.contains(id) && st.index.get(id).is_some_and(|e| &e.path == p)
        })
        .map(|(id, _)| id)
        .collect();
    st.gone = gone;
    LOOKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

static LOOKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many times the files have been looked for: what was worked out from an earlier look
/// is worked out again.
pub fn looks() -> u64 {
    LOOKS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Save the index whole or not at all: a crash mid-write doesn't lose it. Called after
/// a change, with `STATE` let go, so the file is written without holding anyone up. One
/// write at a time, each of the index as it is then: the last write has the last change.
fn write_index() {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let (json, file) = {
        let st = STATE.read().unwrap();
        (serde_json::to_vec(&st.index), st.file.clone())
    };
    let Ok(json) = json else { return };
    let tmp = file.with_extension("json.tmp");
    if let Err(e) = std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, &file)) {
        log::warn!("couldn't save the downloads index: {e}");
    }
}

pub fn folder() -> PathBuf {
    STATE.read().unwrap().folder.clone()
}

pub fn set_folder(folder: PathBuf) {
    STATE.write().unwrap().folder = folder;
}

/// Whether an album's or playlist's own download puts it in a folder of its own.
pub fn per_list() -> bool {
    STATE.read().unwrap().per_list
}

pub fn set_per_list(on: bool) {
    STATE.write().unwrap().per_list = on;
}

pub fn file_lyrics() -> FileLyrics {
    STATE.read().unwrap().file_lyrics
}

/// Whether an album's folder goes in one named after its artist.
pub fn per_artist() -> bool {
    STATE.read().unwrap().per_artist
}

pub fn set_per_artist(on: bool) {
    STATE.write().unwrap().per_artist = on;
}

/// Settings › Downloads › Delete songs that leave kept playlists.
static CLEANUP: AtomicBool = AtomicBool::new(false);

/// Whether songs a playlist kept downloaded saved go when it no longer lists them.
pub fn cleanup() -> bool {
    CLEANUP.load(Ordering::Relaxed)
}

/// Turned off, every song saved for a kept playlist is the listener's from then on.
pub fn set_cleanup(on: bool) {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    CLEANUP.store(on, Ordering::Relaxed);
}

/// Whether the song `id` has an entry, its file there or not.
pub fn indexed(id: &str) -> bool {
    STATE.read().unwrap().index.contains_key(id)
}

pub fn default_spec() -> crate::convert::DownloadSpec {
    STATE.read().unwrap().default_spec
}

pub fn set_default_spec(spec: crate::convert::DownloadSpec) {
    STATE.write().unwrap().default_spec =
        crate::convert::DownloadSpec::new(spec.format, spec.quality);
}

pub fn file_org() -> FileOrganization {
    STATE.read().unwrap().org.clone()
}

pub fn set_file_org(org: FileOrganization) {
    STATE.write().unwrap().org = org;
}

pub fn entry_format(video_id: &str) -> Option<crate::convert::DownloadFormat> {
    let st = STATE.read().unwrap();
    let e = st.index.get(video_id)?;
    e.format.or_else(|| {
        e.path
            .extension()
            .and_then(|s| s.to_str())
            .map(crate::convert::DownloadFormat::from_key)
    })
}

/// Change what files' lyrics tags hold, and retag every downloaded song to match (in the
/// background; only files whose tag changes are written).
pub fn set_file_lyrics(m: FileLyrics) {
    let ids: Vec<String> = {
        let mut st = STATE.write().unwrap();
        if st.file_lyrics == m {
            return;
        }
        st.file_lyrics = m;
        st.index
            .keys()
            .filter(|id| !st.gone.contains(*id))
            .cloned()
            .collect()
    };
    std::thread::spawn(move || {
        for id in ids {
            retag(&id);
        }
    });
}

/// The listener's lyrics source order, per-song picks and per-song timing ("videoId|source"
/// → seconds later), which the files' lyrics follow.
struct Choice {
    order: Vec<(Provider, bool)>,
    pins: HashMap<String, Provider>,
    offsets: HashMap<String, f32>,
}

static CHOICE: LazyLock<RwLock<Choice>> = LazyLock::new(|| {
    RwLock::new(Choice {
        order: Provider::ALL.iter().map(|p| (*p, true)).collect(),
        pins: HashMap::new(),
        offsets: HashMap::new(),
    })
});

/// Take on the listener's source order, picks and timing (at start, and when they change).
pub fn set_lyric_choice(
    order: Vec<(Provider, bool)>,
    pins: HashMap<String, Provider>,
    offsets: HashMap<String, f32>,
) {
    *CHOICE.write().unwrap() = Choice {
        order,
        pins,
        offsets,
    };
}

/// After the listener picks another source for a song: its file's lyrics follow, when
/// it's downloaded (in the background).
pub fn lyrics_picked(video_id: &str) {
    if path(video_id).is_none() {
        return;
    }
    let id = video_id.to_owned();
    std::thread::spawn(move || retag(&id));
}

/// After the listener retimes a song: its file follows once the clicks stop for 2 s, so a
/// few ‹ +0.1s › in a row write it once.
pub fn lyrics_retimed(video_id: &str) {
    if path(video_id).is_none() {
        return;
    }
    let id = video_id.to_owned();
    std::thread::spawn(move || {
        if retime_settled(&id, || {
            std::thread::sleep(std::time::Duration::from_secs(2))
        }) {
            retag(&id);
        }
    });
}

/// Counts this song's click, waits (`wait`), and says whether it's still its last click
/// then. Each song counts its own: retiming another doesn't cancel this one's write.
fn retime_settled(video_id: &str, wait: impl FnOnce()) -> bool {
    static CLICKS: LazyLock<Mutex<HashMap<String, u64>>> = LazyLock::new(Default::default);
    let me = {
        let mut clicks = CLICKS.lock().unwrap_or_else(|e| e.into_inner());
        let n = clicks.entry(video_id.to_owned()).or_default();
        *n += 1;
        *n
    };
    wait();
    let mut clicks = CLICKS.lock().unwrap_or_else(|e| e.into_inner());
    let last = clicks.get(video_id) == Some(&me);
    if last {
        clicks.remove(video_id);
    }
    last
}

/// Ask for a new folder (the system picker, on its own thread).
pub fn pick_folder(ctx: &egui::Context) {
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        if let Some(dir) = crate::ui::picking(|| rfd::FileDialog::new().set_title(crate::tr!("settings-download-folder")).set_directory(folder()).pick_folder()) {
            set_folder(dir);
            ctx.request_repaint();
        }
    });
}

pub fn open_folder() {
    let dir = folder();
    let _ = std::fs::create_dir_all(&dir);
    open_dir(&dir);
}

/// Open a folder in the file manager.
pub fn open_dir(dir: &Path) {
    // Quoted: unquoted, explorer reads a comma in it as the end of the folder.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let dir: PathBuf = dir.components().collect();
        let _ = std::process::Command::new("explorer")
            .raw_arg(format!("\"{}\"", dir.display()))
            .spawn();
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(dir).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = crate::open::url(dir);
}

/// Open the song's folder in Explorer with the file selected.
pub fn show_file(path: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn();
    }
    // macOS: Finder reveals it.
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn();
    // Linux: the file manager's ShowItems selects it (Nautilus, Dolphin, Nemo, …);
    // without one, just open the folder.
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // dbus-send splits an array at commas: one in the name is escaped.
        let uri = url::Url::from_file_path(path)
            .map(|u| u.to_string().replace(',', "%2C"))
            .unwrap_or_default();
        let shown = std::process::Command::new("dbus-send")
            .args([
                "--session",
                "--print-reply",
                "--dest=org.freedesktop.FileManager1",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
            ])
            .arg(format!("array:string:{uri}"))
            .arg("string:")
            .output()
            .is_ok_and(|o| o.status.success());
        if !shown && let Some(dir) = path.parent() {
            let _ = crate::open::url(dir);
        }
    }
}

/// Show an album's or playlist's downloads (`tracks`: its songs, when known): its own
/// folder when it has one, else the first of its songs, selected, in the folder that has
/// most of them. Disk work, on its own thread.
pub fn show_list(id: &str, tracks: &[Track]) {
    let (id, tracks) = (id.to_owned(), tracks.to_vec());
    std::thread::spawn(move || {
        let (own, files) = {
            let st = STATE.read().unwrap();
            let own: Vec<PathBuf> = st
                .index
                .values()
                .filter(|e| e.list.as_deref() == Some(id.as_str()))
                .map(|e| e.path.clone())
                .collect();
            let files: Vec<PathBuf> = tracks
                .iter()
                .filter_map(|t| entry_for(&st, t))
                .map(|e| e.path.clone())
                .collect();
            (own, files)
        };
        let here = |v: Vec<PathBuf>| v.into_iter().filter(|p| p.is_file()).collect();
        match to_show(here(own), here(files), &folder()) {
            Some(Shown::Folder(dir)) => open_dir(&dir),
            Some(Shown::File(file)) => show_file(&file),
            // Its files went since the last look: the downloads folder.
            None => open_dir(&folder()),
        }
    });
}

#[derive(Debug, PartialEq)]
enum Shown {
    Folder(PathBuf),
    File(PathBuf),
}

/// What Show in folder shows of a list: the folder its songs were saved in (`own`), one
/// under the downloads folder `root` (`is_list_dir`) before one elsewhere; else the first of its
/// songs' files (`files`, in its order) in the folder that has most of them.
fn to_show(own: Vec<PathBuf>, files: Vec<PathBuf>, root: &Path) -> Option<Shown> {
    let dirs = || own.iter().filter_map(|p| p.parent());
    if let Some(dir) = dirs().filter(|d| is_list_dir(d, root)).min().or_else(|| dirs().min()) {
        return Some(Shown::Folder(dir.to_path_buf()));
    }
    // Each file once (two rows can be one song), in the list's order.
    let mut seen = HashSet::new();
    let files: Vec<&PathBuf> = files.iter().filter(|f| seen.insert(*f)).collect();
    let mut count: HashMap<&Path, usize> = HashMap::new();
    for dir in files.iter().filter_map(|f| f.parent()) {
        *count.entry(dir).or_default() += 1;
    }
    // Most files, then the first folder by name: the same one every time.
    let (dir, _) = count
        .into_iter()
        .max_by(|(a, x), (b, y)| x.cmp(y).then(b.cmp(a)))?;
    files
        .into_iter()
        .find(|f| f.parent() == Some(dir))
        .map(|f| Shown::File(f.clone()))
}

/// The song's file, if it's downloaded and still there.
pub fn path(video_id: &str) -> Option<PathBuf> {
    STATE
        .read()
        .unwrap()
        .index
        .get(video_id)
        .map(|e| e.path.clone())
        .filter(|p| p.is_file())
}

/// The file of a downloaded song, or of a music video's song version: what its menu
/// shows in the folder. Disk work.
pub fn file_for(t: &Track) -> Option<PathBuf> {
    path(&t.id).or_else(|| {
        let p = entry_for(&STATE.read().unwrap(), t).map(|e| e.path.clone());
        p.filter(|p| p.is_file())
    })
}

/// Whether all these songs are downloaded, as last looked (no look at the files now, so
/// it's quick enough for the UI thread; startup and Library › Downloads look).
/// A music video counts when its song version is.
pub fn all_listed(tracks: &[Track]) -> bool {
    let st = STATE.read().unwrap();
    let videos = song_versions(&st, tracks);
    tracks.iter().all(|t| listed_now(&st, &videos, t))
}

/// The songs not downloaded, as last looked (see `all_listed`).
#[allow(dead_code)]
pub fn not_listed(tracks: &[Track]) -> Vec<Track> {
    let st = STATE.read().unwrap();
    let videos = song_versions(&st, tracks);
    tracks
        .iter()
        .filter(|t| !listed_now(&st, &videos, t))
        .cloned()
        .collect()
}
/// Whether this song is downloaded (or, a music video, its song version), as last looked
/// (see `all_listed`): for the mark on its row.
pub fn is_listed(t: &Track) -> bool {
    entry_for(&STATE.read().unwrap(), t).is_some()
}

pub struct PlaybackFile {
    pub song: Option<Track>,
    path: PathBuf,
    duration_ms: u64,
    loudness_db: Option<f32>,
}

/// Playback prefers the listed upload, then a downloaded song version if allowed.
/// The check uses either the last known availability or the file itself. Copy only
/// the candidates so a disk check never holds the index lock.
fn resolve_playback(id: &str, allow_song: bool, clean: bool, mut here: impl FnMut(&str, &Path, bool) -> bool) -> Option<PlaybackFile> {
    let candidates = {
        let st = STATE.read().unwrap();
        let file = |id: &str, e: &Entry, song| (id.to_owned(), !st.gone.contains(id), PlaybackFile {
            song, path: e.path.clone(), duration_ms: e.duration_ms, loudness_db: e.loudness_db,
        });
        let own = st.index.get(id).map(|e| file(id, e, None));
        let songs = st.by_video.get(id).filter(|_| allow_song).into_iter().flatten().filter_map(|id| {
            let e = st.index.get(id)?;
            let song = e.song.as_ref().or(e.track.as_ref()).filter(|t| !(clean && t.explicit))?;
            Some(file(id, e, Some(song.clone())))
        });
        own.into_iter().chain(songs).collect::<Vec<_>>()
    };
    candidates.into_iter().find_map(|(id, listed, file)| here(&id, &file.path, listed).then_some(file))
}

/// A kept playlist row's playability as last checked, without touching the disk.
pub fn can_play(t: &Track, allow_song: bool, clean: bool) -> bool {
    resolve_playback(&t.id, allow_song && t.music_video, clean, |_, _, listed| listed).is_some()
}

/// The downloaded file playback can use. Disk work.
pub fn playback_file(id: &str, allow_song: bool, clean: bool) -> Option<PlaybackFile> {
    resolve_playback(id, allow_song, clean, |_, path, _| path.is_file())
}

#[derive(Default)]
pub struct CheckedPlaylist {
    pub queue: Option<(Vec<Track>, usize)>,
    pub missing: HashSet<String>,
}

/// Check only the files these rows could play, and keep each occurrence in order.
pub fn check_playback_queue(tracks: Vec<Track>, picked: Option<usize>, allow_song: bool, clean: bool) -> CheckedPlaylist {
    let since = saves();
    let mut checked = HashMap::new();
    let mut queue = Vec::new();
    let mut start = picked.is_none().then_some(0);
    for (i, t) in tracks.into_iter().enumerate() {
        let file = resolve_playback(&t.id, allow_song && t.music_video, clean, |id, path, _| {
            if let Some((checked_path, here)) = checked.get(id)
                && checked_path == path
            {
                return *here;
            }
            let here = path.is_file();
            checked.insert(id.to_owned(), (path.to_path_buf(), here));
            here
        });
        if file.is_some() {
            if picked == Some(i) {
                start = Some(queue.len());
            }
            queue.push(t);
        }
    }
    // Apply only these observations, leaving alone files saved again during the check.
    let mut st = STATE.write().unwrap();
    let saved: HashSet<_> = st.saved.get(since..).unwrap_or_default().iter().cloned().collect();
    let mut missing = HashSet::new();
    let mut changed = false;
    for (id, (path, here)) in checked {
        if !saved.contains(&id) && st.index.get(&id).is_some_and(|e| e.path == path) {
            if here {
                changed |= st.gone.remove(&id);
            } else {
                changed |= st.gone.insert(id.clone());
                missing.insert(id);
            }
        }
    }
    if changed {
        LOOKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    let queue = start.filter(|_| !queue.is_empty()).map(|i| (queue, i));
    CheckedPlaylist { queue, missing }
}

/// Whether any of these songs are downloaded, as last looked (see `all_listed`).
pub fn any_listed(tracks: &[Track]) -> bool {
    let st = STATE.read().unwrap();
    let videos = song_versions(&st, tracks);
    tracks.iter().any(|t| listed_now(&st, &videos, t))
}

/// Whether songs were saved in the album or playlist `id`'s own folder, as last looked.
pub fn has_list_folder(id: &str) -> bool {
    let st = STATE.read().unwrap();
    st.index
        .iter()
        .any(|(song, e)| e.list.as_deref() == Some(id) && !st.gone.contains(song))
}

/// The music videos whose song versions are downloaded, when there are any among `tracks`.
fn song_versions<'a>(st: &'a State, tracks: &[Track]) -> HashSet<&'a str> {
    match tracks.iter().any(|t| t.music_video) {
        true => st
            .index
            .iter()
            .filter(|(id, _)| !st.gone.contains(*id))
            .flat_map(|(_, e)| e.stands_for.iter().chain(&e.videos))
            .map(String::as_str)
            .collect(),
        false => HashSet::new(),
    }
}

fn listed_now(st: &State, videos: &HashSet<&str>, t: &Track) -> bool {
    (st.index.contains_key(&t.id) && !st.gone.contains(&t.id))
        || (t.music_video && videos.contains(t.id.as_str()))
}

/// The entry of a song's file, or of a music video's song version, unless it was gone
/// when last looked.
fn entry_for<'a>(st: &'a State, t: &Track) -> Option<&'a Entry> {
    let here = |(id, e): (&String, &'a Entry)| (!st.gone.contains(id)).then_some(e);
    st.index
        .get_key_value(&t.id)
        .and_then(here)
        .or_else(|| match t.music_video {
            true => st
                .by_video
                .get(&t.id)
                .into_iter()
                .flatten()
                .filter_map(|id| st.index.get_key_value(id))
                .find_map(here),
            false => None,
        })
}

/// The downloaded song version of the music video `video_id`, if its file is still there.
pub fn song_for(video_id: &str) -> Option<Track> {
    let st = STATE.read().unwrap();
    st.index
        .values()
        .find(|e| e.stands_for(video_id) && e.path.is_file())
        .and_then(|e| e.song.clone().or_else(|| e.track.clone()))
}

/// The file `id` plays from: its own, or its song version's when it's a music video.
fn file_of(id: &str) -> Option<PathBuf> {
    let st = STATE.read().unwrap();
    // A file that's gone isn't played from (`entry_for`), so it isn't read either.
    // Only the song versions' files are looked at, not every download's.
    let there = |e: &&Entry| e.path.is_file();
    st.index
        .get(id)
        .filter(there)
        .or_else(|| {
            st.index
                .values()
                .find(|e| e.stands_for(id) && e.path.is_file())
        })
        .map(|e| e.path.clone())
}

/// The cover tagged in `id`'s downloaded file (see `file_of`), for the background's
/// colours when the art can't be fetched, as offline. Reads the file: disk work.
pub fn cover(id: &str) -> Option<Vec<u8>> {
    let path = file_of(id)?;
    crate::convert::read_cover(&path)
}

/// The downloaded song `song_id` is the song version of the music video `video_id` too.
/// Writes the index: disk work.
pub fn link_video(song_id: &str, video_id: &str) {
    {
        let mut st = STATE.write().unwrap();
        let Some(e) = st.index.get_mut(song_id) else {
            return;
        };
        if !add_video(&mut e.stands_for, &mut e.videos, video_id) {
            return;
        }
        if e.song.is_none() {
            e.song = e.track.clone();
        }
        st.relink();
    }
    write_index();
}

/// The song's file if it's downloaded and still there; then, given `for_video`, it's
/// that music video's song version too. Disk work.
pub fn reuse(song_id: &str, for_video: Option<&str>) -> Option<PathBuf> {
    let path = path(song_id)?;
    if let Some(v) = for_video {
        link_video(song_id, v);
    }
    Some(path)
}

/// Make a song version stand for the music video `video_id` too: the first one it's
/// for, else one more. False when it did already.
fn add_video(first: &mut Option<String>, videos: &mut Vec<String>, video_id: &str) -> bool {
    if first.as_deref() == Some(video_id) || videos.iter().any(|v| v == video_id) {
        return false;
    }
    match first {
        None => *first = Some(video_id.to_owned()),
        Some(_) => videos.push(video_id.to_owned()),
    }
    true
}

/// Every downloaded song whose file is still there, newest first: Library › Downloads.
/// A song version is listed as the song (its file plays for the music video too).
pub fn all() -> Vec<Track> {
    let (entries, since) = {
        let st = STATE.read().unwrap();
        (
            st.index
                .iter()
                .map(|(id, e)| (id.clone(), e.clone()))
                .collect::<Vec<_>>(),
            st.saved.len(),
        )
    };
    let mut missing = Vec::new();
    let mut found: Vec<(std::time::SystemTime, Track)> = entries
        .into_iter()
        .filter_map(|(id, e)| {
            let Some(meta) = std::fs::metadata(&e.path).ok().filter(|m| m.is_file()) else {
                missing.push((id, e.path));
                return None;
            };
            let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            Some((modified, listed(id, e)))
        })
        .collect();
    set_gone(missing, since);
    found.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    found.into_iter().map(|(_, t)| t).collect()
}

/// How many songs have been saved this session. Read before `all`: `saved_since` from
/// it gives the ones saved after.
pub fn saves() -> usize {
    STATE.read().unwrap().saved.len()
}

/// The songs saved this session after the first `from`, newest first (each once), and
/// where to ask from next time. From the index alone, no look at the disk: quick enough
/// for the UI thread as each song of a run lands.
pub fn saved_since(from: usize) -> (usize, Vec<Track>) {
    let st = STATE.read().unwrap();
    let mut seen = HashSet::new();
    let tracks = st
        .saved
        .get(from..)
        .unwrap_or_default()
        .iter()
        .rev()
        .filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| Some(listed(id.clone(), st.index.get(id)?.clone())))
        .collect();
    (st.saved.len(), tracks)
}

/// A downloaded song as Library › Downloads lists it: as the song (its file plays for the
/// music video too).
fn listed(id: String, e: Entry) -> Track {
    let mut t = e
        .track
        .or(e.song)
        .unwrap_or_else(|| from_tags(&id, &e.path));
    t.id = id;
    (t.music_video, t.video) = (false, false);
    if e.duration_ms > 0 {
        t.duration = Some((e.duration_ms / 1000) as u32);
    }
    t
}

/// A song downloaded before the index kept its details: title, artists and album from
/// the file's tags, else the file's name.
fn from_tags(id: &str, path: &Path) -> Track {
    crate::convert::read_track_tags(id, path)
}

/// What a downloaded file's tags say, .m4a or .opus.
#[allow(dead_code)]
#[derive(Default, Debug, PartialEq)]
struct FileTags {
    title: Option<String>,
    artists: Vec<String>,
    album: Option<String>,
    track_nr: Option<u16>,
    explicit: bool,
    cover: Option<Vec<u8>>,
    lyrics: Option<String>,
}

/// Vorbis comment names: the usual ones, and Explicit as foobar2000 and MusicBrainz
/// Picard write it.
#[allow(dead_code)]
const TITLE: &str = "TITLE";
#[allow(dead_code)]
const ARTIST: &str = "ARTIST";
#[allow(dead_code)]
const ALBUM_ARTIST: &str = "ALBUMARTIST";
#[allow(dead_code)]
const ALBUM: &str = "ALBUM";
#[allow(dead_code)]
const TRACK_NUMBER: &str = "TRACKNUMBER";
#[allow(dead_code)]
const ADVISORY: &str = "ITUNESADVISORY";
#[allow(dead_code)]
const LYRICS: &str = "LYRICS";

#[allow(dead_code)]
fn is_opus(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "opus")
}

#[allow(dead_code)]
fn read_tags(path: &Path) -> anyhow::Result<FileTags> {
    if is_opus(path) {
        use lofty::ogg::OggPictureStorage;
        let tag = opus_tags(path)?;
        let text = |key| tag.get(key).map(str::to_owned);
        let front = tag.pictures().iter().find(|(p, _)| p.pic_type() == lofty::picture::PictureType::CoverFront);
        return Ok(FileTags {
            title: text(TITLE),
            artists: tag.get_all(ARTIST).map(str::to_owned).collect(),
            album: text(ALBUM),
            // "3" or "3/12".
            track_nr: tag.get(TRACK_NUMBER).and_then(|n| n.split('/').next()?.trim().parse().ok()),
            explicit: tag.get(ADVISORY) == Some("1"),
            cover: front.or(tag.pictures().first()).map(|(p, _)| p.data().to_vec()),
            lyrics: text(LYRICS),
        });
    }
    let tag = mp4ameta::Tag::read_from_path(path)?;
    Ok(FileTags {
        title: tag.title().map(str::to_owned),
        artists: tag.artists().map(str::to_owned).collect(),
        album: tag.album().map(str::to_owned),
        track_nr: tag.track_number(),
        explicit: tag.advisory_rating() == Some(mp4ameta::AdvisoryRating::Explicit),
        cover: tag.artwork().map(|img| img.data.to_vec()),
        lyrics: tag.lyrics().map(str::to_owned),
    })
}

/// An .opus file's Vorbis comments (with its pictures).
#[allow(dead_code)]
fn opus_tags(path: &Path) -> anyhow::Result<lofty::ogg::tag::VorbisComments> {
    use lofty::prelude::*;
    let mut file = std::fs::File::open(path)?;
    let opus = lofty::ogg::OpusFile::read_from(&mut file, lofty::config::ParseOptions::new().read_properties(false))?;
    Ok(opus.vorbis_comments().clone())
}

/// A downloaded song that was saved without its plays (the list it came from had none).
pub fn lacks_plays(video_id: &str) -> bool {
    STATE
        .read()
        .unwrap()
        .index
        .get(video_id)
        .and_then(|e| e.track.as_ref())
        .is_some_and(|t| t.plays.is_none())
}

/// Keep a downloaded song's plays, looked up after it was saved.
pub fn set_plays(video_id: &str, plays: u64) {
    {
        let mut st = STATE.write().unwrap();
        let Some(t) = st.index.get_mut(video_id).and_then(|e| e.track.as_mut()) else {
            return;
        };
        t.plays = Some(plays);
    }
    write_index();
}

/// A downloaded song's length in seconds, as its file has it.
pub fn duration(video_id: &str) -> Option<u32> {
    let ms = STATE
        .read()
        .unwrap()
        .index
        .get(video_id)
        .map(|e| e.duration_ms)?;
    (ms > 0).then_some((ms / 1000) as u32)
}

/// Where a song's lyrics are kept: `<data dir>/lyrics/<video id>.json`.
fn lyrics_file(video_id: &str) -> Option<PathBuf> {
    let id: String = video_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let dir = STATE.read().unwrap().file.parent()?.join("lyrics");
    (!id.is_empty()).then(|| dir.join(format!("{id}.json")))
}

/// A downloaded song's lyrics file: every source that had lyrics, and the source its
/// audio file's lyrics tag was last written from.
#[derive(Serialize, Deserialize)]
struct SavedLyrics {
    #[serde(flatten)]
    set: LyricsSet,
    /// The source's key ("" for none). Not there in lyrics saved before it was kept: their
    /// file's tag is brought in line once, the next time the song plays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tagged: Option<String>,
}

fn read_saved(file: &Path) -> Option<SavedLyrics> {
    let saved: SavedLyrics = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    (!saved.set.sources.is_empty()).then_some(saved)
}

/// The lyrics saved for a downloaded song, every source that had them.
pub fn saved_lyrics(video_id: &str) -> Option<LyricsSet> {
    path(video_id)?;
    read_saved(&lyrics_file(video_id)?).map(|s| s.set)
}

/// How long ago a downloaded song's lyrics were last saved. None when unknown, or when
/// the file is dated later than now (the clock was put back): they're looked up again.
pub fn saved_lyrics_age(video_id: &str) -> Option<std::time::Duration> {
    file_age(&lyrics_file(video_id)?)
}

fn file_age(file: &Path) -> Option<std::time::Duration> {
    let saved = std::fs::metadata(file).ok()?.modified().ok()?;
    std::time::SystemTime::now().duration_since(saved).ok()
}

/// Keep a downloaded song's lyrics for offline, and bring the file's lyrics tag (for
/// other players) up to date. Nothing for a song that isn't downloaded, or lyrics that
/// are empty.
pub fn save_lyrics(video_id: &str, set: &LyricsSet) {
    save_lyrics_if(video_id, set, || true);
}

/// `save_lyrics`, when `keep` (asked once it's this write's turn) still wants it: an
/// automatic look that finished after custom lyrics were saved doesn't write over them.
pub fn save_lyrics_if(video_id: &str, set: &LyricsSet, keep: impl FnOnce() -> bool) {
    let (Some(audio), Some(file)) = (path(video_id), lyrics_file(video_id)) else { return };
    if set.sources.is_empty() {
        return;
    }
    // The lyrics and the tag noted with them are written together, so a retag can't put
    // back what they replace.
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    if keep() {
        save_locked(&audio, &file, video_id, set, chosen_source);
    }
}

/// Write `set` to the lyrics `file` and `audio`'s tag. Call with `WRITING` held. A tag
/// that couldn't be written isn't noted: it's tried again the next time the song plays.
fn save_locked(audio: &Path, file: &Path, video_id: &str, set: &LyricsSet, chosen: impl Fn(&str, &LyricsSet) -> Option<Provider>) {
    let tagged = tag_lyrics_locked(audio, video_id, set, chosen).map(tag_key);
    let json = serde_json::to_vec(&SavedLyrics { set: set.clone(), tagged }).unwrap_or_default();
    let saved = file.parent().map(std::fs::create_dir_all).transpose().and_then(|_| std::fs::write(file, json));
    if let Err(e) = saved {
        log::warn!("couldn't save the lyrics of {video_id}: {e}");
    }
}

/// A downloaded song's custom lyrics were cleared: it keeps the automatic `set` instead,
/// and when the look finished and found none, the custom lyrics it was saved and tagged
/// with go, its other tags staying. A look that failed part way (`incomplete`) and found
/// nothing leaves the file and tag alone. Nothing when `keep` (asked once it's this
/// write's turn) no longer wants it, as when custom lyrics were saved again meanwhile.
/// The saved lyrics that couldn't be removed are an error.
pub fn reset_lyrics(video_id: &str, set: &LyricsSet, keep: impl FnOnce() -> bool) -> std::io::Result<()> {
    let (Some(audio), Some(file)) = (path(video_id), lyrics_file(video_id)) else { return Ok(()) };
    reset_files(&audio, &file, video_id, set, chosen_source, keep)
}

fn reset_files(audio: &Path, file: &Path, video_id: &str, set: &LyricsSet, chosen: impl Fn(&str, &LyricsSet) -> Option<Provider>, keep: impl FnOnce() -> bool) -> std::io::Result<()> {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    if !keep() {
        return Ok(());
    }
    if !set.sources.is_empty() {
        save_locked(audio, file, video_id, set, chosen);
        return Ok(());
    }
    if set.incomplete {
        return Ok(());
    }
    match std::fs::remove_file(file) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    if audio.extension().is_some_and(|e| e == "m4a" || e == "opus")
        && let Err(e) = write_lyrics(audio, None)
    {
        log::warn!("couldn't clear the lyrics tag of {}: {e:#}", audio.display());
    }
    Ok(())
}

/// A downloaded song with custom lyrics keeps those: saved and tagged when what it has
/// is something else (they were set before it was downloaded, say), and a tag that
/// couldn't be written is tried again. `custom` is read once it's this write's turn, so
/// a reset or newer save meanwhile isn't undone.
pub fn keep_custom_lyrics(video_id: &str, custom: impl FnOnce() -> Option<LyricsSet>) {
    let (Some(audio), Some(file)) = (path(video_id), lyrics_file(video_id)) else { return };
    keep_custom_files(&audio, &file, video_id, chosen_source, custom);
}

fn keep_custom_files(audio: &Path, file: &Path, video_id: &str, chosen: impl Fn(&str, &LyricsSet) -> Option<Provider>, custom: impl FnOnce() -> Option<LyricsSet>) {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(set) = custom().filter(|s| !s.sources.is_empty()) else { return };
    let json = |s: &LyricsSet| serde_json::to_value(s).ok();
    match read_saved(file) {
        Some(saved) if json(&saved.set) == json(&set) => {
            sync_tag_locked(audio, file, video_id, chosen, saved, false);
        }
        _ => save_locked(audio, file, video_id, &set, chosen),
    }
}

/// Bring a downloaded song's lyrics tag in line with its saved lyrics.
fn retag(video_id: &str) {
    if let (Some(audio), Some(file)) = (path(video_id), lyrics_file(video_id)) {
        sync_tag(&audio, &file, video_id, chosen_source, true);
    }
}

/// A downloaded song plays with lyrics saved recently enough not to be looked up again:
/// when the source its file's tag should hold has changed since it was written (the
/// source order did, say), the tag follows. No lookup, and nothing written otherwise.
pub fn follow_lyric_choice(video_id: &str) {
    if let (Some(audio), Some(file)) = (path(video_id), lyrics_file(video_id)) {
        sync_tag(&audio, &file, video_id, chosen_source, false);
    }
}

/// Retag `audio` from the lyrics saved in `file` (`always`, or when the source `chosen`
/// picks isn't the one last tagged), and note the source there, leaving the file's age
/// as it was: it still says when the lyrics were last looked up. True when it retagged;
/// a tag that couldn't be written isn't noted.
fn sync_tag(audio: &Path, file: &Path, video_id: &str, chosen: impl Fn(&str, &LyricsSet) -> Option<Provider>, always: bool) -> bool {
    // Read once it's this one's turn, so lyrics saved meanwhile aren't written over.
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(saved) = read_saved(file) else { return false };
    sync_tag_locked(audio, file, video_id, chosen, saved, always)
}

/// `sync_tag` with `WRITING` held and `saved` read from `file` under it.
fn sync_tag_locked(audio: &Path, file: &Path, video_id: &str, chosen: impl Fn(&str, &LyricsSet) -> Option<Provider>, mut saved: SavedLyrics, always: bool) -> bool {
    let behind = |saved: &SavedLyrics, key: &str| saved.tagged.as_deref() != Some(key);
    if !always && !behind(&saved, &tag_key(chosen(video_id, &saved.set))) {
        return false;
    }
    // What's noted is the source the tag was just written from.
    let Some(source) = tag_lyrics_locked(audio, video_id, &saved.set, chosen) else { return false };
    let key = tag_key(source);
    if behind(&saved, &key) {
        saved.tagged = Some(key);
        let modified = std::fs::metadata(file).and_then(|m| m.modified());
        let kept = std::fs::write(file, serde_json::to_vec(&saved).unwrap_or_default())
            .and_then(|_| std::fs::File::options().write(true).open(file)?.set_modified(modified?));
        if let Err(e) = kept {
            log::warn!("couldn't note the lyrics tag of {video_id}: {e}");
        }
    }
    true
}

/// The source `video_id`'s file's lyrics tag is written from, by the listener's choice.
fn chosen_source(video_id: &str, set: &LyricsSet) -> Option<Provider> {
    let c = CHOICE.read().unwrap();
    crate::lyrics::choose(&c.order, &c.pins, video_id, set)
}

fn tag_key(source: Option<Provider>) -> String {
    source.map_or("", |p| p.key()).to_owned()
}

/// Write the lyrics tag `video_id`'s file should have, when it has something else. Call
/// with `WRITING` held: what it should hold is worked out once it's this one's turn, so a
/// write that waited can't put back a pick or setting that a write before it replaced.
/// The source (`chosen` picks it) the tag was written from, or that it would be for a
/// file that has none; None when the tag couldn't be written.
fn tag_lyrics_locked(audio: &Path, video_id: &str, set: &LyricsSet, chosen: impl Fn(&str, &LyricsSet) -> Option<Provider>) -> Option<Option<Provider>> {
    let source = chosen(video_id, set);
    let supported = audio.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "m4a" | "mp3" | "opus" | "flac" | "wav"
        )
    });
    if !supported || !audio.exists() {
        return Some(source);
    }
    let want = {
        let c = CHOICE.read().unwrap();
        let shift = source.and_then(|p| c.offsets.get(&format!("{video_id}|{}", p.key()))).map_or(0, |s| (s * 1000.0).round() as i32);
        tag_text(set, source, file_lyrics(), shift)
    };
    match write_lyrics(audio, want.as_deref()) {
        Ok(()) => Some(source),
        Err(e) => {
            log::warn!("couldn't tag the lyrics of {}: {e:#}", audio.display());
            None
        }
    }
}

/// Set a downloaded audio file's lyrics tag to `want` (none: no tag).
fn write_lyrics(audio: &Path, want: Option<&str>) -> anyhow::Result<()> {
    crate::convert::update_lyrics_tag(audio, want).map(|_| ())
}

/// Write embedded lyrics tags into `audio` when `embed_lyrics` is ON, and separate `.lrc` / `.txt`
/// files ONLY when `save_separate_lyrics` is ON. Never creates sidecars if embedding fails.
/// Returns `Some(warning)` when embedding was attempted and failed.
#[allow(dead_code)]
fn tag_lyrics(audio: &Path, video_id: &str, set: &LyricsSet) -> Option<String> {
    let supported = audio.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "m4a" | "mp3" | "opus" | "flac" | "wav"
        )
    });
    if !supported {
        return None;
    }
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let org = file_org();
    let mode = file_lyrics();
    let (embed_want, separate_want) = {
        let c = CHOICE.read().unwrap();
        let source = crate::lyrics::choose(&c.order, &c.pins, video_id, set);
        let shift = source
            .and_then(|p| c.offsets.get(&format!("{video_id}|{}", p.key())))
            .map_or(0, |s| (s * 1000.0).round() as i32);
        let embed = if org.embed_lyrics {
            let embed_mode = if mode == FileLyrics::Off {
                FileLyrics::Synced
            } else {
                mode
            };
            tag_text(set, source, embed_mode, shift)
        } else {
            None
        };
        let separate = if org.save_separate_lyrics {
            let sep_mode = match org.separate_lyrics_format {
                SeparateLyricsFormat::Lrc => FileLyrics::Synced,
                SeparateLyricsFormat::Txt => FileLyrics::Plain,
            };
            tag_text(set, source, sep_mode, shift)
        } else {
            None
        };
        (embed, separate)
    };

    if org.save_separate_lyrics {
        write_separate_lyrics_file(
            audio,
            Some(org.separate_lyrics_format),
            separate_want.as_deref(),
        );
    }

    if org.embed_lyrics {
        if let Err(e) = crate::convert::update_lyrics_tag(audio, embed_want.as_deref()) {
            log::warn!("couldn't embed lyrics into {}: {e:#}", audio.display());
            let name = audio
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| video_id.to_owned());
            return Some(format!(
                "Downloaded {name}, but couldn't embed lyrics into file metadata: {e}"
            ));
        }
    } else if let Err(e) = crate::convert::update_lyrics_tag(audio, None) {
        log::debug!("couldn't clear lyrics tag in {}: {e:#}", audio.display());
    }
    None
}

fn write_separate_lyrics_file(
    audio: &Path,
    format: Option<SeparateLyricsFormat>,
    want: Option<&str>,
) {
    let lrc = audio.with_extension("lrc");
    let txt = audio.with_extension("txt");
    match (format, want) {
        (Some(SeparateLyricsFormat::Lrc), Some(text)) => {
            let tmp = audio.with_extension("lrc.part");
            if std::fs::write(&tmp, text.as_bytes())
                .and_then(|_| std::fs::rename(&tmp, &lrc))
                .is_err()
            {
                let _ = std::fs::remove_file(&tmp);
            }
            let _ = std::fs::remove_file(&txt);
        }
        (Some(SeparateLyricsFormat::Txt), Some(text)) => {
            let tmp = audio.with_extension("txt.part");
            if std::fs::write(&tmp, text.as_bytes())
                .and_then(|_| std::fs::rename(&tmp, &txt))
                .is_err()
            {
                let _ = std::fs::remove_file(&tmp);
            }
            let _ = std::fs::remove_file(&lrc);
        }
        _ => {
            let _ = std::fs::remove_file(&lrc);
            let _ = std::fs::remove_file(&txt);
        }
    }
}

/// What a file's lyrics tag holds: the `source`'s lyrics, as the setting says, timed
/// `shift_ms` later than the source has them.
fn tag_text(
    set: &LyricsSet,
    source: Option<Provider>,
    mode: FileLyrics,
    shift_ms: i32,
) -> Option<String> {
    let l = set.get(source?)?;
    let text = match mode {
        FileLyrics::Synced => crate::lyrics::to_lrc(l, shift_ms),
        FileLyrics::Plain => crate::lyrics::plain_words(l),
        FileLyrics::Off => return None,
    };
    (!text.trim().is_empty()).then_some(text)
}

/// A downloaded song's audio, as a complete stream buffer for playback.
pub fn open(video_id: &str) -> Option<Arc<Shared>> {
    let file = resolve_playback(video_id, false, false, |_, _, _| true)?;
    let data = std::fs::read(&file.path).ok()?;
    log::info!("{video_id}: playing the downloaded file");
    Some(Shared::from_bytes(data, file.duration_ms, file.loudness_db))
}

/// Compute the target destination file path for `(t, spec, list)` without writing yet.
pub fn planned_path(
    t: &Track,
    spec: crate::convert::DownloadSpec,
    list: Option<&ListFolder>,
) -> PathBuf {
    compute_target_path(t, spec.format.extension(), list).0
}

fn allocate_target_path(
    t: &Track,
    ext: &str,
    list: Option<&ListFolder>,
) -> (PathBuf, Option<String>) {
    compute_target_path(t, ext, list)
}

fn compute_target_path(
    t: &Track,
    ext: &str,
    list: Option<&ListFolder>,
) -> (PathBuf, Option<String>) {
    let (mine, dirs, root, org) = {
        let st = STATE.read().unwrap();
        (
            st.index
                .get(&t.id)
                .map(|e| (e.path.clone(), e.list.clone())),
            folders(&st.index),
            st.folder.clone(),
            st.org.clone(),
        )
    };
    let kept = if !org.organize_subfolders {
        mine.as_ref()
            .and_then(|(p, l)| Some((p.parent()?, l.as_ref()?)))
            .filter(|(d, _)| is_list_dir(d, &root))
    } else {
        None
    };
    let (folder, list_id) = match (kept, list) {
        (Some((dir, id)), _) => (dir.to_path_buf(), Some(id.clone())),
        _ => (
            resolve_target_folder(t, list, &dirs, &root, &org),
            list.map(|l| l.id.clone()),
        ),
    };
    let mine = mine.map(|(p, _)| p);
    let stem = build_filename_stem(t, &org);
    let mut path = folder.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while path.exists() && Some(&path) != mine.as_ref() {
        path = folder.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    (path, list_id)
}

#[allow(clippy::too_many_arguments)]
fn record_entry(
    t: &Track,
    path: &Path,
    duration_ms: u64,
    loudness_db: Option<f32>,
    stands_for: Option<String>,
    list: Option<String>,
    format: crate::convert::DownloadFormat,
) {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    {
        let mut st = STATE.write().unwrap();
        // Saved again, it stays the song version of the videos it was already.
        let (mut first, mut videos, kept_for) = st
            .index
            .get(&t.id)
            .map(|e| (e.stands_for.clone(), e.videos.clone(), e.kept_for.clone()))
            .unwrap_or_default();
        if let Some(v) = stands_for {
            add_video(&mut first, &mut videos, &v);
        }
        let song = first.is_some().then(|| t.clone());
        let track = Some(t.clone());
        st.gone.remove(&t.id);
        st.index.insert(
            t.id.clone(),
            Entry {
                path: path.to_path_buf(),
                duration_ms,
                loudness_db,
                stands_for: first,
                videos,
                song,
                track,
                list,
                format: Some(format),
                kept_for,
            },
        );
        st.saved.push(t.id.clone());
        st.relink();
    }
    drop(_writing);
    write_index();
}

/// Write a downloaded song into the folder (`list`'s own, given one) in M4A format and remember it.
#[allow(dead_code)]
pub fn save(
    t: &Track,
    audio: &[u8],
    duration_ms: u64,
    loudness_db: Option<f32>,
    cover: Option<Vec<u8>>,
    stands_for: Option<String>,
    list: Option<&ListFolder>,
) -> anyhow::Result<PathBuf> {
    if audio.get(4..8) == Some(b"ftyp") {
        let cancel = std::sync::atomic::AtomicBool::new(false);
        return save_with_spec(
            t,
            audio,
            duration_ms,
            loudness_db,
            cover,
            stands_for,
            list,
            crate::convert::DownloadSpec::default(),
            None,
            &cancel,
            &mut |_, _| {},
        );
    }
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let (path, list_id) = allocate_target_path(t, "m4a", list);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let part = path.with_extension("m4a.part");
    let guard = crate::convert::TempFileGuard::new(part);
    std::fs::write(guard.path(), audio)?;
    if let Err(e) = crate::convert::tag_file(
        guard.path(),
        crate::convert::DownloadFormat::M4a,
        t,
        cover.as_deref(),
        None,
    ) {
        log::warn!("couldn't tag {}: {e:#}", path.display());
    }
    guard.commit(&path)?;
    record_entry(
        t,
        &path,
        duration_ms,
        loudness_db,
        stands_for,
        list_id,
        crate::convert::DownloadFormat::M4a,
    );
    Ok(path)
}

/// Take a downloaded song off disk: its file, its lyrics, and its place in the index.
/// `None`: it wasn't downloaded (or was already deleted), so there was nothing to do.
pub fn delete(video_id: &str) -> anyhow::Result<Option<PathBuf>> {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let path = delete_held(video_id)?;
    drop(_writing);
    if path.is_some() {
        write_index();
    }
    Ok(path)
}

/// `delete`, with `WRITING` held and the index left to the caller to save.
fn delete_held(video_id: &str) -> anyhow::Result<Option<PathBuf>> {
    let (path, shared) = {
        let st = STATE.read().unwrap();
        let Some(path) = st.index.get(video_id).map(|e| e.path.clone()) else {
            return Ok(None);
        };
        let shared = st
            .index
            .iter()
            .any(|(id, e)| id != video_id && e.path == path);
        (path, shared)
    };
    // Another song's file now has this name (this one's was moved away, and that one saved
    // in its place): only the entry goes.
    if !shared {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    if let Some(l) = lyrics_file(video_id) {
        let _ = std::fs::remove_file(l);
    }
    // Still holding the write lock: a save of this song can't land between the file going
    // and its entry going, and be left out of the index.
    {
        let mut st = STATE.write().unwrap();
        st.index.remove(video_id);
        st.gone.remove(video_id);
        st.relink();
    }
    Ok(Some(path))
}

/// Convert (when needed), tag, and atomically save a downloaded song in `spec.format`.
#[allow(clippy::too_many_arguments)]
pub fn save_with_spec(
    t: &Track,
    audio: &[u8],
    duration_ms: u64,
    loudness_db: Option<f32>,
    cover: Option<Vec<u8>>,
    stands_for: Option<String>,
    list: Option<&ListFolder>,
    spec: crate::convert::DownloadSpec,
    data_dir: Option<&Path>,
    cancel: &std::sync::atomic::AtomicBool,
    on_progress: &mut dyn FnMut(crate::convert::ConvertStage, f32),
) -> anyhow::Result<PathBuf> {
    // One save at a time: two songs of the same name would otherwise both find it free,
    // and two lists of the same name the same folder.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let ext = spec.format.extension();
    let (path, list) = allocate_target_path(t, ext, list);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let part = path.with_extension(format!("{ext}.part"));
    let guard = crate::convert::TempFileGuard::new(part);
    crate::convert::convert_and_tag(
        audio,
        duration_ms,
        spec,
        crate::convert::ConversionBackend::Builtin,
        None,
        data_dir,
        guard.path(),
        t,
        cover.as_deref(),
        None,
        cancel,
        on_progress,
    )?;
    guard.commit(&path)?;
    record_entry(
        t,
        &path,
        duration_ms,
        loudness_db,
        stands_for,
        list,
        spec.format,
    );
    Ok(path)
}

/// Reject empty strings and placeholder metadata (`null`, `unknown`, `N/A`, etc.).
fn clean_meta_part(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "null"
            | "none"
            | "unknown"
            | "unknown artist"
            | "unknown album"
            | "n/a"
            | "na"
            | "undefined"
    ) {
        return None;
    }
    Some(trimmed.to_owned())
}

fn clean_artist_line(t: &Track) -> Option<String> {
    let parts: Vec<String> = t
        .artists
        .iter()
        .filter_map(|a| clean_meta_part(&a.name))
        .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Centralized filename generator (`Track Number - Song Title - Artist - Album`), omitting
/// disabled or missing metadata cleanly without stray separators, safe for Windows paths.
pub fn build_filename_stem(t: &Track, org: &FileOrganization) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(4);
    if org.include_track_number
        && let Some(n) = t.track_nr
        && n > 0
    {
        parts.push(format!("{n:02}"));
    }
    if let Some(title) = clean_meta_part(&t.title) {
        parts.push(title);
    }
    if org.include_artist_name
        && let Some(artist) = clean_artist_line(t)
    {
        parts.push(artist);
    }
    if org.include_album_name
        && let Some(album) = t.album.as_ref().and_then(|a| clean_meta_part(&a.name))
    {
        parts.push(album);
    }
    let joined = parts.join(" - ");
    let clean = safe_name(&joined, 150);
    if clean.is_empty() {
        let fallback = safe_name(&t.id, 150);
        if fallback.is_empty() {
            "track".to_owned()
        } else {
            fallback
        }
    } else {
        clean
    }
}

/// Centralized folder organization resolver supporting customizable subfolder hierarchies
/// (`Artist`, `Artist / Album`, `Album`, `Main`) or legacy per-list behavior when disabled.
pub fn resolve_target_folder(
    t: &Track,
    list: Option<&ListFolder>,
    dirs: &HashSet<(PathBuf, Option<String>)>,
    root: &Path,
    org: &FileOrganization,
) -> PathBuf {
    if !org.organize_subfolders {
        return match list {
            Some(l) => list_dir(dirs, root, l),
            None => root.to_path_buf(),
        };
    }

    let sanitize_dir = |s: &str| {
        let d = safe_name(s, 60);
        (!d.is_empty()).then_some(d)
    };
    let artist_dir = t
        .artists
        .iter()
        .find_map(|a| clean_meta_part(&a.name))
        .and_then(|s| sanitize_dir(&s));
    let album_dir = t
        .album
        .as_ref()
        .and_then(|a| clean_meta_part(&a.name))
        .or_else(|| list.and_then(|l| clean_meta_part(&l.name)))
        .and_then(|s| sanitize_dir(&s));

    match org.subfolder_mode {
        SubfolderMode::Main => root.to_path_buf(),
        SubfolderMode::Artist => match artist_dir {
            Some(a) => root.join(a),
            None => root.to_path_buf(),
        },
        SubfolderMode::Album => match album_dir {
            Some(alb) => root.join(alb),
            None => root.to_path_buf(),
        },
        SubfolderMode::ArtistAlbum => match (artist_dir, album_dir) {
            (Some(a), Some(alb)) => root.join(a).join(alb),
            (Some(a), None) => root.join(a),
            (None, Some(alb)) => root.join(alb),
            (None, None) => root.to_path_buf(),
        },
    }
}

/// The song `id`, just saved at `path` for the playlists kept downloaded `lists` alone,
/// goes when they all let it go (with the setting on). Only that entry, and only while
/// it's still that file: a video it's the song version of is left as it is.
pub fn tag_kept(id: &str, path: &Path, lists: &[String]) {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    if !cleanup() || lists.is_empty() {
        return;
    }
    let changed = match STATE.write().unwrap().index.get_mut(id) {
        Some(e) if e.path == path && e.kept_for != lists => {
            e.kept_for = lists.to_vec();
            true
        }
        _ => false,
    };
    drop(_writing);
    if changed {
        write_index();
    }
}

/// The songs of `ids` (a music video's song version for a video) are the listener's now,
/// downloaded by hand: no kept playlist lets them go. Songs not downloaded are left out.
pub fn clear_kept(ids: &[String]) {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let changed = {
        let mut st = STATE.write().unwrap();
        let State { index, by_video, .. } = &mut *st;
        let mut changed = false;
        for id in ids {
            let songs = by_video.get(id).into_iter().flatten().chain(index.contains_key(id).then_some(id));
            let songs: Vec<String> = songs.cloned().collect();
            for song in songs {
                if let Some(e) = index.get_mut(&song)
                    && !e.kept_for.is_empty()
                {
                    e.kept_for.clear();
                    changed = true;
                }
            }
        }
        changed
    };
    drop(_writing);
    if changed {
        write_index();
    }
}

/// The playlists kept downloaded are `kept`, and `lists` the songs each lists, read whole.
/// A song on disk for a playlist no longer kept is the listener's from then on, as
/// stopping keeps what's downloaded. With every kept playlist in `lists`, the songs saved
/// for them take on each that lists them and let go of each that doesn't, and one none
/// of its playlists lists any more is taken off disk; with any missing, nothing else is
/// done. With the setting off, every song is the listener's. Returns the songs deleted.
pub fn relist(kept: &[String], lists: &[(String, Vec<String>)]) -> Vec<(String, PathBuf)> {
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let (freed, changed) = {
        let mut st = STATE.write().unwrap();
        let lists: Vec<(&str, HashSet<&str>)> = lists.iter().map(|(id, songs)| (id.as_str(), songs.iter().map(String::as_str).collect())).collect();
        let whole = kept.iter().all(|k| lists.iter().any(|(id, _)| id == k));
        match cleanup() {
            true => relist_index(&mut st.index, kept, whole.then_some(&lists[..])),
            false => relist_index(&mut st.index, &[], None),
        }
    };
    let mut deleted = Vec::new();
    for id in &freed {
        match delete_held(id) {
            Ok(Some(path)) => deleted.push((id.clone(), path)),
            Ok(None) => {}
            Err(e) => log::warn!("{id}: not kept downloaded any more, but couldn't be deleted: {e:#}"),
        }
    }
    drop(_writing);
    if changed {
        write_index();
    }
    if !deleted.is_empty() {
        log::info!("deleted {} songs no playlist kept downloaded lists any more", deleted.len());
    }
    deleted
}

/// `relist`'s look through the index, with `lists` none when not all are there. Returns
/// the songs no kept playlist wants any more, and whether anything changed.
fn relist_index(index: &mut HashMap<String, Entry>, kept: &[String], lists: Option<&[(&str, HashSet<&str>)]>) -> (Vec<String>, bool) {
    let (mut freed, mut changed) = (Vec::new(), false);
    for (id, e) in index.iter_mut().filter(|(_, e)| !e.kept_for.is_empty()) {
        if e.kept_for.iter().any(|l| !kept.contains(l)) {
            e.kept_for.clear();
            changed = true;
            continue;
        }
        let Some(lists) = lists else { continue };
        for (list, listed) in lists {
            let lists_it = listed.contains(id.as_str()) || e.stands_for.iter().chain(&e.videos).any(|v| listed.contains(v.as_str()));
            let had = e.kept_for.iter().any(|l| l == list);
            if lists_it && !had {
                e.kept_for.push((*list).to_owned());
                changed = true;
            } else if !lists_it && had {
                e.kept_for.retain(|l| l != list);
                changed = true;
            }
        }
        if e.kept_for.is_empty() {
            freed.push(id.clone());
        }
    }
    freed.sort();
    (freed, changed)
}

/// The name an album's or playlist's folder takes: "Artist - Album" for an album with an
/// artist on all its songs (the first song's first such), else its title.
pub fn list_name(title: &str, album: bool, tracks: &[Track]) -> String {
    match list_artist(tracks) {
        Some(a) if album => format!("{a} - {title}"),
        _ => title.to_owned(),
    }
}

/// The artist on all of `tracks` (the first song's first such), if there's one.
fn list_artist(tracks: &[Track]) -> Option<&str> {
    let on_all = |a: &str| tracks.iter().all(|t| t.artists.iter().any(|b| b.name.trim() == a));
    tracks.first().and_then(|t| t.artists.iter().map(|a| a.name.trim()).find(|a| !a.is_empty() && on_all(a)))
}

/// Whether `dir` is where a list's folder goes: right under `root`, or under an artist's
/// folder there.
fn is_list_dir(dir: &Path, root: &Path) -> bool {
    let under = |d: &Path| d.parent().is_some_and(|r| same_dir(r, root));
    under(dir) || dir.parent().is_some_and(under)
}

/// The folder for `list`'s songs, under `root` (in its artist's folder there, given one):
/// the one its songs were saved in before (renamed since, or the setting changed, it keeps
/// it), else one by its name that's free, "Name (2)" and on when it's taken (on disk, or
/// by another list's songs).
fn list_dir(dirs: &HashSet<(PathBuf, Option<String>)>, root: &Path, list: &ListFolder) -> PathBuf {
    let before = dirs.iter().filter(|(d, l)| l.as_deref() == Some(list.id.as_str()) && is_list_dir(d, root)).map(|(d, _)| d).min();
    if let Some(dir) = before {
        return dir.to_path_buf();
    }
    // Shorter still: it's one more name in every path below.
    let artist = list.artist.as_deref().map(|a| safe_name(a, 40)).filter(|a| !a.is_empty());
    let root = &artist.map_or_else(|| root.to_path_buf(), |a| root.join(a));
    // Short, so its songs' paths stay within Windows' 260 characters most programs need.
    let name = Some(safe_name(&list.name, 60))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| safe_name(&list.id, 60));
    // An empty folder isn't (one left by a save that failed).
    let used = |dir: &Path| dir.exists() && !dir.read_dir().is_ok_and(|mut d| d.next().is_none());
    let taken = |dir: &Path| used(dir) || dirs.iter().any(|(d, _)| same_dir(d, dir));
    let mut dir = root.join(&name);
    let mut n = 2;
    while taken(&dir) {
        dir = root.join(format!("{name} ({n})"));
        n += 1;
    }
    dir
}

/// The folders songs are in, each with the list it's for (none: not a list's).
fn folders(index: &HashMap<String, Entry>) -> HashSet<(PathBuf, Option<String>)> {
    index
        .values()
        .filter_map(|e| Some((e.path.parent()?.to_path_buf(), e.list.clone())))
        .collect()
}

/// The same folder: on Windows, whatever the case of its letters.
/// Part by part, so "D:/Music/" is "D:\Music" too.
fn same_dir(a: &Path, b: &Path) -> bool {
    match cfg!(windows) {
        true => {
            let parts = |p: &Path| {
                p.components()
                    .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
                    .collect::<Vec<_>>()
            };
            parts(a) == parts(b)
        }
        false => a.components().eq(b.components()),
    }
}

/// `name` safe as a Windows file or folder name, of at most `max` characters (and 200
/// bytes, for Linux's 255 with room for " (2).webm.part"): none that Windows refuses, no dot or space at the end, and not a name it keeps for devices
/// (`CON`, `NUL`, `COM1`, …). Empty when nothing's left.
pub(crate) fn safe_name(name: &str, max: usize) -> String {
    let clean: String = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let mut bytes = 0;
    let clean: String = clean
        .trim()
        .chars()
        .take(max)
        .take_while(|c| {
            bytes += c.len_utf8();
            bytes <= 200
        })
        .collect();
    let clean = clean.trim_end_matches(['.', ' ']);
    // Windows goes by the part before the first dot ("nul.m4a" is NUL too).
    let base = clean.split('.').next().unwrap_or_default();
    let device = base.trim_end().to_ascii_uppercase();
    let numbered = |p: &str| {
        device.strip_prefix(p).is_some_and(|n| {
            let mut c = n.chars();
            matches!(
                (c.next(), c.next()),
                (Some('1'..='9' | '¹' | '²' | '³'), None)
            )
        })
    };
    match matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || numbered("COM")
        || numbered("LPT")
    {
        true => format!("{base}_{}", &clean[base.len()..]),
        false => clean.to_owned(),
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Link;

    #[test]
    fn file_names_are_safe_on_windows() {
        let track = |title: &str, artists: Vec<Link>| Track {
            id: "abc".into(),
            title: title.into(),
            artists,
            ..Default::default()
        };
        let t = track(
            "What? / Why: \"Now\"...",
            vec![Link {
                name: "AC/DC".into(),
                id: None,
            }],
        );
        let org = FileOrganization::default();
        assert_eq!(
            build_filename_stem(&t, &org),
            "What_ _ Why_ _Now_... - AC_DC"
        );
        assert_eq!(build_filename_stem(&track("...", Vec::new()), &org), "abc");
        assert_eq!(build_filename_stem(&track("Con", Vec::new()), &org), "Con_");
    }

    #[test]
    fn folder_names_are_safe_on_windows() {
        assert_eq!(safe_name("Drama: Act I?", 100), "Drama_ Act I_");
        assert_eq!(safe_name("  Mix.  ", 100), "Mix");
        assert_eq!(safe_name("nul", 100), "nul_");
        assert_eq!(safe_name("con. air", 100), "con_. air");
        assert_eq!(safe_name("COM3", 100), "COM3_");
        assert_eq!(safe_name("COM0", 100), "COM0");
        assert_eq!(safe_name("com¹", 100), "com¹_");
        // Long names in a script of wide letters stay within 200 bytes.
        assert_eq!(safe_name(&"漢".repeat(90), 100).len(), 198);
        assert_eq!(safe_name("Console", 100), "Console");
        // Cut short, it doesn't end in a space or a dot either.
        assert_eq!(safe_name("ab. cd", 4), "ab");
        assert_eq!(safe_name("???", 100), "___");
        assert_eq!(safe_name(" . ", 100), "");
    }

    #[test]
    fn albums_are_named_with_their_artist() {
        let by = |artist: &str| Track {
            artists: vec![Link {
                name: artist.into(),
                id: None,
            }],
            ..Default::default()
        };
        assert_eq!(
            list_name("Greatest Hits", true, &[by("Queen"), by("Queen")]),
            "Queen - Greatest Hits"
        );
        assert_eq!(list_name("Now 100", true, &[by("A"), by("B")]), "Now 100");
        // A guest first on one song: the album's artist all the same.
        let guest = Track {
            artists: vec![
                Link {
                    name: "Guest".into(),
                    id: None,
                },
                Link {
                    name: "Queen".into(),
                    id: None,
                },
            ],
            ..Default::default()
        };
        assert_eq!(
            list_name("Hits", true, &[by("Queen"), guest]),
            "Queen - Hits"
        );
        assert_eq!(list_name("Mix", false, &[by("Queen")]), "Mix");
        assert_eq!(list_name("Empty", true, &[]), "Empty");

        // With the artist's folder above it, an album's is its title alone.
        let of = |title: &str, album: bool, tracks: &[Track], by_artist: bool| {
            let l = ListFolder::of("id", title, album, tracks, by_artist);
            (l.artist, l.name)
        };
        assert_eq!(of("Hits", true, &[by("Queen"), by("Queen")], true), (Some("Queen".into()), "Hits".into()));
        assert_eq!(of("Hits", true, &[by("Queen")], false), (None, "Queen - Hits".into()));
        // No one artist on all of it, or a playlist: as without.
        assert_eq!(of("Now 100", true, &[by("A"), by("B")], true), (None, "Now 100".into()));
        assert_eq!(of("Mix", false, &[by("Queen")], true), (None, "Mix".into()));
    }

    #[test]
    fn an_album_goes_in_its_artists_folder() {
        let root = std::env::temp_dir().join(format!("ytm-rs-artist-dir-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let album = |id: &str, name: &str, artist: Option<&str>| ListFolder { id: id.into(), name: name.into(), artist: artist.map(str::to_owned) };
        let mut index = HashMap::new();

        let hits = root.join("Queen").join("Hits");
        assert_eq!(list_dir(&folders(&index), &root, &album("A1", "Hits", Some("Queen"))), hits);
        // Its songs went there: so do the next, with the setting off since too.
        index.insert("s1".into(), entry(hits.join("s1.m4a"), Some("A1")));
        assert_eq!(list_dir(&folders(&index), &root, &album("A1", "Queen - Hits", None)), hits);
        // Another of the artist's albums, and one of the same name.
        assert_eq!(list_dir(&folders(&index), &root, &album("A2", "Jazz", Some("Queen"))), root.join("Queen").join("Jazz"));
        assert_eq!(list_dir(&folders(&index), &root, &album("A3", "Hits", Some("Queen"))), root.join("Queen").join("Hits (2)"));
        // Another artist's album of that name is free to take it.
        assert_eq!(list_dir(&folders(&index), &root, &album("A4", "Hits", Some("ABBA"))), root.join("ABBA").join("Hits"));
        // An album saved before the setting was on stays where it is.
        index.insert("s2".into(), entry(root.join("Queen - Jazz").join("s2.m4a"), Some("A2")));
        assert_eq!(list_dir(&folders(&index), &root, &album("A2", "Jazz", Some("Queen"))), root.join("Queen - Jazz"));
        // An artist's name that leaves nothing: no folder for it.
        assert_eq!(list_dir(&folders(&index), &root, &album("A5", "Dots", Some(" . "))), root.join("Dots"));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn entry(path: PathBuf, list: Option<&str>) -> Entry {
        Entry {
            path,
            duration_ms: 0,
            loudness_db: None,
            stands_for: None,
            videos: Vec::new(),
            song: None,
            track: None,
            list: list.map(str::to_owned),
            format: None,
            kept_for: Vec::new(),
        }
    }

    #[test]
    fn each_list_gets_a_folder_of_its_own() {
        let root =
            std::env::temp_dir().join(format!("ytm-rs-list-dir-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let list = |id: &str, name: &str| ListFolder { id: id.into(), name: name.into(), artist: None };
        let mut index = HashMap::new();

        // A new list: its name.
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL1", "Mix: 1")),
            root.join("Mix_ 1")
        );
        // A loose song is no list's folder.
        index.insert("loose".into(), entry(root.join("a.m4a"), None));
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL1", "Mix")),
            root.join("Mix")
        );
        // Its songs went there: so do the next, renamed since or not.
        index.insert(
            "s1".into(),
            entry(root.join("Mix").join("s1.m4a"), Some("PL1")),
        );
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL1", "Renamed")),
            root.join("Mix")
        );
        // Another list of the same name.
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL2", "Mix")),
            root.join("Mix (2)")
        );
        // A folder that's there already and isn't a list's.
        std::fs::create_dir_all(root.join("Mine")).unwrap();
        std::fs::write(root.join("Mine").join("x.txt"), "").unwrap();
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL3", "Mine")),
            root.join("Mine (2)")
        );
        // An empty one is free to take.
        std::fs::create_dir_all(root.join("Left")).unwrap();
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL5", "Left")),
            root.join("Left")
        );
        // A list's folder under a downloads folder that's no longer the one: a new one here.
        index.insert("s2".into(), entry(root.with_extension("old").join("Jazz").join("s2.m4a"), Some("PL4")));
        assert_eq!(list_dir(&folders(&index), &root, &list("PL4", "Jazz")), root.join("Jazz"));
        // A folder by the same name but for case is the same one on Windows.
        #[cfg(windows)]
        {
            index.insert(
                "s3".into(),
                entry(root.join("Rock").join("s3.m4a"), Some("PL6")),
            );
            assert_eq!(
                list_dir(&folders(&index), &root, &list("PL7", "rock")),
                root.join("rock (2)")
            );
        }
        // No name left: its id.
        assert_eq!(
            list_dir(&folders(&index), &root, &list("PL5", "...")),
            root.join("PL5")
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn show_in_folder_opens_a_lists_folder_else_selects_its_songs() {
        let root = PathBuf::from("music");
        let (mix, loose) = (root.join("Mix"), |n: &str| root.join(n));
        // Its own folder, one under the downloads folder first.
        let own = vec![
            root.join("old").join("Mix").join("a.m4a"),
            mix.join("b.m4a"),
        ];
        assert_eq!(
            to_show(own, vec![loose("c.m4a")], &root),
            Some(Shown::Folder(mix.clone()))
        );
        assert_eq!(
            to_show(
                vec![PathBuf::from("elsewhere/Mix/a.m4a")],
                Vec::new(),
                &root
            ),
            Some(Shown::Folder(PathBuf::from("elsewhere/Mix")))
        );
        // Loose songs: the list's first in the folder with most of them, each file once.
        let files = vec![
            mix.join("x.m4a"),
            mix.join("x.m4a"),
            mix.join("x.m4a"),
            loose("b.m4a"),
            loose("a.m4a"),
        ];
        assert_eq!(
            to_show(Vec::new(), files, &root),
            Some(Shown::File(loose("b.m4a")))
        );
        assert_eq!(to_show(Vec::new(), Vec::new(), &root), None);
    }

    #[test]
    fn a_kept_song_goes_only_when_none_of_its_kept_playlists_lists_it() {
        let kept_for = |lists: &[&str]| Entry { kept_for: lists.iter().map(|l| (*l).to_owned()).collect(), ..entry(PathBuf::from("x.m4a"), None) };
        let mut index = HashMap::from([
            ("shared".to_owned(), kept_for(&["A", "B"])),
            ("only_a".to_owned(), kept_for(&["A"])),
            ("hand".to_owned(), kept_for(&[])),
            ("song".to_owned(), Entry { stands_for: Some("video".into()), ..kept_for(&["A"]) }),
            ("unkept".to_owned(), kept_for(&["C"])),
            ("joined".to_owned(), kept_for(&["A"])),
        ]);
        let lists_of = |index: &HashMap<String, Entry>, id: &str| index[id].kept_for.clone();
        let kept = ["A".to_owned(), "B".to_owned()];
        let set = |ids: &[&'static str]| ids.iter().copied().collect::<HashSet<&str>>();

        // A lets go of all but the music video whose song version this is; B, loaded too,
        // lists two of them.
        let (freed, changed) = relist_index(&mut index, &kept, Some(&[("A", set(&["video"])), ("B", set(&["shared", "joined"]))]));
        assert!(changed);
        assert_eq!(freed, ["only_a"]);
        assert_eq!(lists_of(&index, "shared"), ["B"], "B still lists it");
        assert_eq!(lists_of(&index, "joined"), ["B"], "B lists it too, so it's B's now");
        assert_eq!(lists_of(&index, "song"), ["A"], "A lists its music video");
        // Downloaded by hand: never a kept playlist's to let go.
        assert!(lists_of(&index, "hand").is_empty());
        // C isn't kept any more: what it downloaded is the listener's now, not freed.
        assert!(lists_of(&index, "unkept").is_empty());

        // Not all of them there: nothing's let go, as a song may have moved to the one missing.
        let (freed, changed) = relist_index(&mut index, &kept, None);
        assert!(freed.is_empty() && !changed);
        // Then neither lists anything: each lets go of its own.
        let (freed, _) = relist_index(&mut index, &kept, Some(&[("A", set(&[])), ("B", set(&[]))]));
        assert_eq!(freed, ["joined", "shared", "song"], "only_a was let go before: it's the listener's or gone by now");
    }

    #[test]
    fn a_song_version_stands_for_each_video_once() {
        let (mut first, mut videos) = (None, Vec::new());
        assert!(add_video(&mut first, &mut videos, "v1"));
        assert!(add_video(&mut first, &mut videos, "v2"));
        assert!(!add_video(&mut first, &mut videos, "v1"));
        assert!(!add_video(&mut first, &mut videos, "v2"));
        assert_eq!(
            (first.as_deref(), videos),
            (Some("v1"), vec!["v2".to_owned()])
        );
    }

    /// The only test that sets up `STATE`: saving, linking videos and what Library ›
    /// Downloads takes on, in a folder of its own.
    #[test]
    fn saves_link_videos_and_are_taken_on() {
        let dir =
            std::env::temp_dir().join(format!("ytm-rs-downloads-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        init(
            &dir,
            &dir.join("music").display().to_string(),
            false,
            FileLyrics::Synced,
        );
        let song = |id: &str, title: &str| Track {
            id: id.into(),
            title: title.into(),
            ..Default::default()
        };
        let from = saves();

        let a = save(
            &song("a", "Same"),
            b"not mp4",
            61_000,
            None,
            None,
            Some("va".into()),
            None,
        )
        .unwrap();
        let b = save(&song("b", "Same"), b"not mp4", 0, None, None, None, None).unwrap();
        assert_ne!(a, b, "two songs of one name get a file each");
        assert!(a.is_file() && b.is_file());

        // Saved again, a song keeps its file and the videos it stood for.
        assert_eq!(
            save(
                &song("a", "Same"),
                b"not mp4",
                61_000,
                None,
                None,
                Some("vb".into()),
                None
            )
            .unwrap(),
            a
        );
        link_video("a", "vc");
        link_video("a", "va");
        assert_eq!(reuse("a", Some("vd")), Some(a.clone()));
        assert_eq!(reuse("missing", Some("ve")), None);
        {
            let st = STATE.read().unwrap();
            let e = &st.index["a"];
            assert_eq!(e.stands_for.as_deref(), Some("va"));
            assert_eq!(e.videos, ["vb", "vc", "vd"]);
            assert!(e.song.is_some());
        }
        assert_eq!(song_for("vc").map(|t| t.id), Some("a".to_owned()));
        // The cover's read from the song's own file, a music video's from its song version's.
        assert_eq!(
            (file_of("a"), file_of("vc"), file_of("b")),
            (Some(a.clone()), Some(a.clone()), Some(b.clone()))
        );
        assert_eq!(file_of("missing"), None);
        // Not an .m4a, so no cover, and nothing breaks.
        assert_eq!(cover("a"), None);

        // Written to disk with every change, read back whole.
        let written: HashMap<String, Entry> =
            serde_json::from_slice(&std::fs::read(dir.join("downloads.json")).unwrap()).unwrap();
        assert_eq!(written["a"].videos, ["vb", "vc", "vd"]);
        assert!(written.contains_key("b"));

        // Newest first, each once, without the music video flags; then nothing new.
        let (seen, new) = saved_since(from);
        assert_eq!(
            new.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
        assert_eq!(new[0].duration, Some(61));
        assert_eq!(saved_since(seen), (seen, Vec::new()));

        // Lists' songs go in their own folders, two lists of one name in one each; the
        // loose songs stay where they are.
        let music = dir.join("music");
        let mix = |id: &str| ListFolder { id: id.into(), name: "Mix".into(), artist: None };
        let c = save(&song("c", "C"), b"not mp4", 0, None, None, None, Some(&mix("PL1"))).unwrap();
        let d = save(&song("d", "D"), b"not mp4", 0, None, None, None, Some(&mix("PL2"))).unwrap();
        let e = save(&song("e", "E"), b"not mp4", 0, None, None, None, Some(&mix("PL1"))).unwrap();
        assert_eq!((c.parent(), d.parent(), e.parent()), (Some(&*music.join("Mix")), Some(&*music.join("Mix (2)")), Some(&*music.join("Mix"))));
        assert!(has_list_folder("PL1") && has_list_folder("PL2") && !has_list_folder("PL3"));
        assert_eq!((path("a"), path("c")), (Some(a.clone()), Some(c.clone())));
        let written: HashMap<String, Entry> =
            serde_json::from_slice(&std::fs::read(dir.join("downloads.json")).unwrap()).unwrap();
        assert_eq!(
            (written["c"].list.as_deref(), written["a"].list.as_deref()),
            (Some("PL1"), None)
        );
        assert!(
            any_listed(&[song("x", "X"), song("c", "C")])
                && !all_listed(&[song("x", "X"), song("c", "C")])
        );
        assert_eq!(
            not_listed(&[song("x", "X"), song("c", "C")])
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["x"]
        );
        // A row's mark: the song itself, or a music video whose song version is downloaded.
        let video = |id: &str| Track {
            music_video: true,
            ..song(id, "V")
        };
        assert!(is_listed(&song("c", "C")) && is_listed(&video("vc")));
        assert!(!is_listed(&song("x", "X")) && !is_listed(&video("vx")));

        // A cover tagged the way a download is, read back: a file with no audio, just the
        // boxes the tags need.
        let mut mvhd = [&b"\0\0\0\x6cmvhd"[..], &[0; 100]].concat();
        mvhd[20..24].copy_from_slice(&1000u32.to_be_bytes()); // its timescale
        let m4a = [
            &b"\0\0\0\x14ftypM4A \0\0\0\0M4A "[..],
            b"\0\0\0\x74moov",
            &mvhd,
            b"\0\0\0\x08mdat",
        ]
        .concat();
        let mut png = Vec::new();
        image::RgbImage::from_pixel(4, 4, image::Rgb([30, 90, 220]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        save(
            &song("f", "F"),
            &m4a,
            0,
            None,
            Some(png.clone()),
            Some("vf".into()),
            None,
        )
        .unwrap();
        assert_eq!(
            (cover("f").as_deref(), cover("vf").as_deref()),
            (Some(&png[..]), Some(&png[..]))
        );
        let art = crate::art::process(&cover("f").unwrap()).unwrap();
        assert!(
            art.accent.b() > art.accent.r(),
            "the accent is the cover's blue, not {:?}",
            art.accent
        );
        // The video saved on its own too, but that file is gone: its song version's plays,
        // so its cover is taken.
        std::fs::remove_file(save(&song("vf", "VF"), &m4a, 0, None, None, None, None).unwrap())
            .unwrap();
        assert_eq!(cover("vf").as_deref(), Some(&png[..]));

        // Kept playlists and playback agree about a video whose song alone was saved.
        let vc = video("vc");
        assert!(can_play(&vc, true, false));
        assert!(!can_play(&vc, false, false));
        assert_eq!(playback_file(&vc.id, true, false).and_then(|f| f.song).map(|t| t.id), Some("a".into()));
        assert!(playback_file(&vc.id, false, false).is_none());
        assert!(open(&vc.id).is_none());

        // The check keeps the picked occurrence, even when it skips a deleted file or
        // a version the playback setting doesn't allow.
        assert!(can_play(&song("c", "C"), true, false));
        std::fs::remove_file(&c).unwrap();
        let c = song("c", "C");
        let a = song("a", "Same");
        let tracks = vec![a.clone(), c.clone(), vc.clone(), a];
        for (allow_song, ids) in [(true, &["a", "vc", "a"][..]), (false, &["a", "a"][..])] {
            let result = check_playback_queue(tracks.clone(), Some(3), allow_song, false);
            let (queue, start) = result.queue.unwrap();
            assert_eq!(queue.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ids);
            assert_eq!(start, ids.len() - 1);
            assert_eq!(result.missing, HashSet::from(["c".to_owned()]));
        }
        assert!(!can_play(&c, true, false));
        assert!(check_playback_queue(tracks.clone(), Some(1), true, false).queue.is_none());
        assert!(check_playback_queue(tracks, Some(2), false, false).queue.is_none());

        save(&vc, b"not mp4", 0, None, None, None, None).unwrap();
        for allow_song in [true, false] {
            assert!(can_play(&vc, allow_song, false));
            assert!(playback_file(&vc.id, allow_song, false).is_some_and(|f| f.song.is_none()));
        }
        assert!(open(&vc.id).is_some());

        // Deleted, a song goes off disk, out of the index and out of the lists.
        assert_eq!(delete("b").unwrap(), Some(b.clone()));
        assert!(!b.exists());
        assert_eq!(path("b"), None);
        assert!(!is_listed(&song("b", "Same")));
        let written: HashMap<String, Entry> =
            serde_json::from_slice(&std::fs::read(dir.join("downloads.json")).unwrap()).unwrap();
        assert!(!written.contains_key("b") && written.contains_key("a"));
        // Nothing left to delete the second time.
        assert_eq!(delete("b").unwrap(), None);
        // An entry whose file name another song's file now has: the entry goes, the file stays.
        let a = STATE.read().unwrap().index["a"].clone();
        STATE
            .write()
            .unwrap()
            .index
            .insert("moved".into(), a.clone());
        assert_eq!(delete("moved").unwrap(), Some(a.path.clone()));
        assert!(a.path.exists() && path("a").is_some() && path("moved").is_none());

        // Kept downloaded: a song goes when its kept playlists let it go, from a list's own
        // folder or the downloads folder itself; one downloaded by hand never does.
        let kept = |lists: &[&str]| lists.iter().map(|l| (*l).to_owned()).collect::<Vec<_>>();
        let ids = |ids: &[&str]| ids.iter().map(|l| (*l).to_owned()).collect::<Vec<_>>();
        let k1 = save(&song("k1", "K1"), b"not mp4", 0, None, None, None, Some(&mix("PLk"))).unwrap();
        let k2 = save(&song("k2", "K2"), b"not mp4", 0, None, None, None, None).unwrap();
        let both = save(&song("both", "Both"), b"not mp4", 0, None, None, None, None).unwrap();
        let hand = save(&song("hand", "Hand"), b"not mp4", 0, None, None, None, None).unwrap();
        assert_eq!(k1.parent(), Some(&*music.join("Mix (3)")));
        let tag_all = || {
            tag_kept("k1", &k1, &kept(&["PLk"]));
            tag_kept("k2", &k2, &kept(&["PLk"]));
            tag_kept("both", &both, &kept(&["PLk", "PLj"]));
        };
        // The setting off: nothing's tagged, so nothing's ever deleted.
        set_cleanup(false);
        tag_all();
        assert!(STATE.read().unwrap().index.values().all(|e| e.kept_for.is_empty()));
        set_cleanup(true);
        tag_all();
        // Only while the entry is still that file.
        tag_kept("hand", &k1, &kept(&["PLk"]));
        // Saved again, it's still on disk for the same playlists.
        save(&song("k2", "K2"), b"not mp4", 0, None, None, None, None).unwrap();
        let written: HashMap<String, Entry> = serde_json::from_slice(&std::fs::read(dir.join("downloads.json")).unwrap()).unwrap();
        assert_eq!((written["k2"].kept_for.clone(), written["hand"].kept_for.clone()), (kept(&["PLk"]), Vec::new()));
        // PLj not loaded: nothing goes, though PLk lets go of k1 and k2.
        let both_kept = kept(&["PLk", "PLj"]);
        assert!(relist(&both_kept, &[("PLk".into(), ids(&["hand"]))]).is_empty());
        assert!(k1.exists() && k2.exists());
        // Turned off: every song is the listener's from then on, and nothing's deleted.
        set_cleanup(false);
        assert!(relist(&both_kept, &[("PLk".into(), ids(&["hand"])), ("PLj".into(), Vec::new())]).is_empty());
        assert!(STATE.read().unwrap().index.values().all(|e| e.kept_for.is_empty()));
        set_cleanup(true);
        tag_all();
        // On, both loaded: what PLk lets go of goes, unless PLj still lists it; by hand stays.
        let mut gone = relist(&both_kept, &[("PLk".into(), ids(&["hand"])), ("PLj".into(), ids(&["both"]))]);
        gone.sort();
        assert_eq!(gone, [("k1".to_owned(), k1.clone()), ("k2".to_owned(), k2.clone())]);
        assert!(!k1.exists() && !k2.exists() && path("k1").is_none());
        assert!(both.exists() && hand.exists());
        // Downloaded by hand meanwhile: it's the listener's, and stays.
        clear_kept(&ids(&["both"]));
        assert!(relist(&both_kept, &[("PLk".into(), Vec::new()), ("PLj".into(), Vec::new())]).is_empty());
        assert!(both.exists());
        set_cleanup(false);

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 1.01 s of stereo Opus in WebM, as YouTube sends it (see `opus::tests`).
    #[allow(dead_code)]
    const OPUS_WEBM: &[u8] = include_bytes!("testdata/opus.webm");

    /// An Ogg file's packets after its two header packets: the audio.
    #[allow(dead_code)]
    fn ogg_audio(file: &Path) -> Vec<Vec<u8>> {
        let mut r = ogg::reading::PacketReader::new(std::fs::File::open(file).unwrap());
        std::iter::from_fn(|| r.read_packet().unwrap()).skip(2).map(|p| p.data).collect()
    }

    #[test]
    fn fragmented_downloads_are_laid_out_plain_keeping_their_date() {
        use crate::m4a::tests::{fragmented, samples};
        let dir = std::env::temp_dir().join(format!("ytm-rs-unfragment-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (old, other) = (dir.join("old.m4a"), dir.join("other.webm"));
        let data = fragmented(&[samples(10, 1), samples(10, 2)]);
        std::fs::write(&old, &data).unwrap();
        std::fs::write(&other, &data).unwrap();
        let then = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(then).unwrap();

        unfragment_all(vec![old.clone(), other.clone(), dir.join("gone.m4a")]);
        assert_eq!(std::fs::read(&old).unwrap(), crate::m4a::unfragment(&data).unwrap());
        assert_eq!(std::fs::metadata(&old).unwrap().modified().unwrap(), then);
        assert_eq!(std::fs::read(&other).unwrap(), data, "only .m4a files");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2, "no part left");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn retiming_one_song_doesnt_cancel_anothers_write() {
        // Song a clicked, then song b while a waits: both get written.
        assert!(retime_settled("retime-a", || assert!(retime_settled(
            "retime-b",
            || {}
        ))));
        // A second click on the same song while the first waits: only the second writes.
        assert!(!retime_settled("retime-a", || assert!(retime_settled(
            "retime-a",
            || {}
        ))));
    }

    #[test]
    fn the_file_gets_the_chosen_sources_lyrics_as_set() {
        use crate::lyrics::{Line, Lyrics, Sync};
        let lyrics = |provider, text: &str| Lyrics { lines: vec![Line { start: 2000, dur: 1000, text: text.into(), ..Default::default() }], sync: Sync::Line, provider, language: None, songwriters: vec![], unison: None };
        let set = LyricsSet { sources: vec![lyrics(Provider::BLyricsRich, "first"), lyrics(Provider::LrclibSynced, "picked")], ..Default::default() };
        let order: Vec<(Provider, bool)> = Provider::ALL.iter().map(|p| (*p, true)).collect();
        let pins = HashMap::from([("v".to_owned(), Provider::LrclibSynced)]);
        let chosen = crate::lyrics::choose(&order, &pins, "v", &set);
        assert_eq!(
            tag_text(&set, chosen, FileLyrics::Synced, 0).as_deref(),
            Some(
                "[00:02.00]picked
[00:03.00]"
            )
        );
        assert_eq!(
            tag_text(&set, chosen, FileLyrics::Synced, -300).as_deref(),
            Some(
                "[00:01.70]picked
[00:02.70]"
            )
        );
        assert_eq!(
            tag_text(&set, chosen, FileLyrics::Plain, 0).as_deref(),
            Some("picked")
        );
        assert_eq!(tag_text(&set, chosen, FileLyrics::Off, 0), None);
        // No pick: the first in order.
        let first = crate::lyrics::choose(&order, &HashMap::new(), "v", &set);
        assert_eq!(
            tag_text(&set, first, FileLyrics::Plain, 0).as_deref(),
            Some("first")
        );
        assert_eq!(tag_text(&set, None, FileLyrics::Synced, 0), None);
        assert_eq!(FileLyrics::from_key(""), FileLyrics::Synced);
        assert!(
            FileLyrics::ALL
                .iter()
                .all(|m| FileLyrics::from_key(m.key()) == *m)
        );
    }

    #[test]
    fn separate_lyrics_export_follows_format_and_cleans_stale_files() {
        let dir = std::env::temp_dir().join(format!("tiyamusic-sidecar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let audio = dir.join("Song - Artist.mp3");
        std::fs::write(&audio, b"stub").unwrap();

        write_separate_lyrics_file(
            &audio,
            Some(SeparateLyricsFormat::Lrc),
            Some("[00:01.00]Line"),
        );
        assert!(audio.with_extension("lrc").is_file());
        assert!(!audio.with_extension("txt").exists());

        write_separate_lyrics_file(&audio, Some(SeparateLyricsFormat::Txt), Some("Line"));
        assert!(!audio.with_extension("lrc").exists());
        assert_eq!(
            std::fs::read_to_string(audio.with_extension("txt")).unwrap(),
            "Line"
        );

        write_separate_lyrics_file(&audio, None, None);
        assert!(!audio.with_extension("lrc").exists());
        assert!(!audio.with_extension("txt").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn filename_customization_combinations_and_missing_metadata() {
        let full = Track {
            id: "id-blinding".into(),
            title: "Blinding Lights".into(),
            artists: vec![Link {
                name: "The Weeknd".into(),
                id: None,
            }],
            album: Some(Link {
                name: "After Hours".into(),
                id: None,
            }),
            track_nr: Some(1),
            ..Default::default()
        };

        // 1. Default: Track OFF, Album OFF, Artist ON -> Title - Artist
        let mut org = FileOrganization::default();
        assert_eq!(
            build_filename_stem(&full, &org),
            "Blinding Lights - The Weeknd"
        );

        // 2. Track ON -> 01 - Title - Artist
        org.include_track_number = true;
        assert_eq!(
            build_filename_stem(&full, &org),
            "01 - Blinding Lights - The Weeknd"
        );

        // 3. Album ON, Track OFF -> Title - Artist - Album
        org.include_track_number = false;
        org.include_album_name = true;
        assert_eq!(
            build_filename_stem(&full, &org),
            "Blinding Lights - The Weeknd - After Hours"
        );

        // 4. All ON -> 01 - Title - Artist - Album
        org.include_track_number = true;
        assert_eq!(
            build_filename_stem(&full, &org),
            "01 - Blinding Lights - The Weeknd - After Hours"
        );

        // 5. Artist OFF, Track ON, Album ON -> 01 - Title - Album
        org.include_artist_name = false;
        assert_eq!(
            build_filename_stem(&full, &org),
            "01 - Blinding Lights - After Hours"
        );

        // 6. All three OFF -> Title only
        org.include_track_number = false;
        org.include_album_name = false;
        assert_eq!(build_filename_stem(&full, &org), "Blinding Lights");

        // 7. Missing / "null" / "unknown" metadata omitted cleanly without stray separators
        let messy = Track {
            id: "id-clean".into(),
            title: "Midnight".into(),
            artists: vec![Link {
                name: "Unknown Artist".into(),
                id: None,
            }],
            album: Some(Link {
                name: "null".into(),
                id: None,
            }),
            track_nr: Some(0),
            ..Default::default()
        };
        let all_on = FileOrganization {
            include_track_number: true,
            include_album_name: true,
            include_artist_name: true,
            ..Default::default()
        };
        assert_eq!(build_filename_stem(&messy, &all_on), "Midnight");
    }

    #[test]
    fn subfolder_organization_modes_and_playlist_album_consistency() {
        let root = Path::new("D:\\Music\\TiyaMusic");
        let dirs = HashSet::new();
        let list = ListFolder {
            id: "PL99".into(),
            name: "Late Night Mix".into(),
            artist: None,
        };
        let track = Track {
            id: "id-track".into(),
            title: "Blinding Lights".into(),
            artists: vec![Link {
                name: "The Weeknd".into(),
                id: None,
            }],
            album: Some(Link {
                name: "After Hours".into(),
                id: None,
            }),
            track_nr: Some(1),
            ..Default::default()
        };

        let mut org = FileOrganization {
            organize_subfolders: true,
            subfolder_mode: SubfolderMode::ArtistAlbum,
            ..Default::default()
        };
        assert_eq!(
            resolve_target_folder(&track, Some(&list), &dirs, root, &org),
            root.join("The Weeknd").join("After Hours")
        );

        org.subfolder_mode = SubfolderMode::Artist;
        assert_eq!(
            resolve_target_folder(&track, Some(&list), &dirs, root, &org),
            root.join("The Weeknd")
        );

        org.subfolder_mode = SubfolderMode::Album;
        assert_eq!(
            resolve_target_folder(&track, None, &dirs, root, &org),
            root.join("After Hours")
        );

        org.subfolder_mode = SubfolderMode::Main;
        assert_eq!(
            resolve_target_folder(&track, Some(&list), &dirs, root, &org),
            root
        );

        // Missing artist degrades gracefully without creating "Unknown" folder
        let no_artist = Track {
            id: "id-no-art".into(),
            title: "Solo".into(),
            artists: vec![Link {
                name: "unknown".into(),
                id: None,
            }],
            album: Some(Link {
                name: "After Hours".into(),
                id: None,
            }),
            ..Default::default()
        };
        org.subfolder_mode = SubfolderMode::ArtistAlbum;
        assert_eq!(
            resolve_target_folder(&no_artist, None, &dirs, root, &org),
            root.join("After Hours")
        );
    }

    #[test]
    fn default_naming_preserves_multi_format_extensions() {
        let t = Track {
            id: "id-1".into(),
            title: "Midnight".into(),
            artists: vec![Link {
                name: "Artist".into(),
                id: None,
            }],
            ..Default::default()
        };
        let stem = build_filename_stem(&t, &FileOrganization::default());
        assert_eq!(stem, "Midnight - Artist");
        for fmt in crate::convert::DownloadFormat::ALL {
            let file_name = format!("{stem}.{}", fmt.extension());
            assert!(file_name.starts_with("Midnight - Artist."));
        }
    }

    #[test]
    fn corrupt_audio_lyrics_embed_error_does_not_create_sidecar_files() {
        use crate::lyrics::{Line, Lyrics, Sync};
        let dir = std::env::temp_dir().join(format!("tiyamusic-fail-lyr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bad_mp3 = dir.join("Midnight - Artist.mp3");
        std::fs::write(&bad_mp3, b"not-a-valid-mp3-frame").unwrap();

        let set = LyricsSet {
            incomplete: false,
            sources: vec![Lyrics {
                lines: vec![Line {
                    start: 1000,
                    dur: 1000,
                    text: "Line".into(),
                    ..Default::default()
                }],
                sync: Sync::Line,
                provider: Provider::LrclibSynced,
                language: None,
                songwriters: vec![],
                unison: None,
            }],
        };

        // Ensure embedding failure returns warning string when embed_lyrics is ON and does NOT
        // silently create .lrc or .txt sidecar files.
        let res = crate::convert::update_lyrics_tag(&bad_mp3, Some("[00:01.00]Line"));
        assert!(res.is_err());
        let warning = tag_lyrics(&bad_mp3, "bad-id", &set);
        // If another parallel test toggled STATE off, ensure no sidecars are created when separate export is off.
        if file_org().embed_lyrics {
            assert!(warning.is_some());
        }
        assert!(!bad_mp3.with_extension("lrc").exists());
        assert!(!bad_mp3.with_extension("txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_organization_settings_round_trip() {
        for m in SubfolderMode::ALL {
            assert_eq!(SubfolderMode::from_key(m.key()), m);
        }
        assert_eq!(
            SubfolderMode::from_key("unknown"),
            SubfolderMode::ArtistAlbum
        );
        for f in SeparateLyricsFormat::ALL {
            assert_eq!(SeparateLyricsFormat::from_key(f.key()), f);
        }
        assert_eq!(
            SeparateLyricsFormat::from_key(""),
            SeparateLyricsFormat::Lrc
        );
        let org = FileOrganization {
            organize_subfolders: true,
            subfolder_mode: SubfolderMode::Album,
            include_track_number: true,
            include_album_name: true,
            include_artist_name: false,
            embed_lyrics: false,
            save_separate_lyrics: true,
            separate_lyrics_format: SeparateLyricsFormat::Txt,
        };
        let encoded = serde_json::to_string(&org).unwrap();
        let decoded: FileOrganization = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, org);
    }

    #[test]
    fn lyrics_saved_with_a_later_date_than_now_are_of_unknown_age() {
        let file = std::env::temp_dir().join(format!("ytm-rs-lyrics-age-test-{}.json", std::process::id()));
        std::fs::write(&file, b"{}").unwrap();
        let set_mtime = |t| std::fs::File::options().write(true).open(&file).unwrap().set_modified(t).unwrap();
        let day = std::time::Duration::from_secs(24 * 3600);
        set_mtime(std::time::SystemTime::now() - day);
        assert!(file_age(&file).is_some_and(|a| a >= day && a < 2 * day));
        // The clock was put back: not "brand new" for weeks, but unknown, so looked up again.
        set_mtime(std::time::SystemTime::now() + day);
        assert_eq!(file_age(&file), None);
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn a_new_source_order_retags_the_file_without_a_lookup_and_only_then() {
        use crate::lyrics::{Line, Lyrics, Sync};
        let dir = std::env::temp_dir().join(format!("ytm-rs-lyrics-tag-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Not an .m4a or .opus: the tag itself is left alone, what's noted is what's checked.
        let (audio, file) = (dir.join("song.mp3"), dir.join("v.json"));
        let lyrics = |provider| Lyrics { lines: vec![Line { start: 0, dur: 1000, text: "la".into(), ..Default::default() }], sync: Sync::Line, provider, language: None, songwriters: vec![], unison: None };
        let set = LyricsSet { sources: vec![lyrics(Provider::BLyricsRich), lyrics(Provider::LrclibSynced)], ..Default::default() };
        let first = |order: [Provider; 2]| move |_: &str, set: &LyricsSet| crate::lyrics::choose(&order.map(|p| (p, true)), &HashMap::new(), "v", set);
        // Saved before the tagged source was noted, a month ago.
        std::fs::write(&file, serde_json::to_vec(&set).unwrap()).unwrap();
        let month_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 24 * 3600);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(month_ago).unwrap();
        let noted = || read_saved(&file).unwrap().tagged;
        let rich = first([Provider::BLyricsRich, Provider::LrclibSynced]);
        // Once, to bring the file's tag in line; noted, and the lyrics keep their age.
        assert!(sync_tag(&audio, &file, "v", rich, false));
        assert_eq!(noted().as_deref(), Some(Provider::BLyricsRich.key()));
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), month_ago);
        // Played again, the order as it was: nothing to do.
        assert!(!sync_tag(&audio, &file, "v", rich, false));
        // LRCLib moved up: retagged from it.
        let lrclib = first([Provider::LrclibSynced, Provider::BLyricsRich]);
        assert!(sync_tag(&audio, &file, "v", lrclib, false));
        assert_eq!(noted().as_deref(), Some(Provider::LrclibSynced.key()));
        assert!(!sync_tag(&audio, &file, "v", lrclib, false));
        // A pick or new timing always retags.
        assert!(sync_tag(&audio, &file, "v", lrclib, true));
        assert_eq!(read_saved(&file).unwrap().set.sources.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_tag_that_couldnt_be_written_isnt_noted() {
        use crate::lyrics::{Line, Lyrics, Sync};
        let dir = std::env::temp_dir().join(format!("ytm-rs-lyrics-tag-fail-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // An .m4a that isn't one: its tag can't be read or written.
        let (audio, file) = (dir.join("song.m4a"), dir.join("v.json"));
        std::fs::write(&audio, b"not an mp4").unwrap();
        let lyrics = Lyrics { lines: vec![Line { start: 0, dur: 1000, text: "la".into(), ..Default::default() }], sync: Sync::Line, provider: Provider::LrclibSynced, language: None, songwriters: vec![], unison: None };
        let set = LyricsSet { sources: vec![lyrics], ..Default::default() };
        std::fs::write(&file, serde_json::to_vec(&set).unwrap()).unwrap();
        let lrclib = |_: &str, _: &LyricsSet| Some(Provider::LrclibSynced);
        assert!(!sync_tag(&audio, &file, "v", lrclib, false));
        assert!(!sync_tag(&audio, &file, "v", lrclib, true));
        // Still not noted: the next play tries again.
        assert_eq!(read_saved(&file).unwrap().tagged, None);
        assert_eq!(std::fs::read(&audio).unwrap(), b"not an mp4");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_reset_with_no_automatic_lyrics_clears_the_saved_ones_and_only_the_lyrics_tag() {
        use crate::lyrics::{Line, Lyrics, Sync};
        let dir = std::env::temp_dir().join(format!("ytm-rs-lyrics-reset-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (audio, file) = (dir.join("song.opus"), dir.join("lyrics").join("o.json"));
        std::fs::write(&audio, crate::opus::webm_to_ogg(OPUS_WEBM).unwrap()).unwrap();
        let t = Track { id: "o".into(), title: "Song".into(), ..Default::default() };
        crate::convert::tag_file(&audio, crate::convert::DownloadFormat::Opus, &t, None, None).unwrap();
        let line = |text: &str| Line { start: 0, dur: 1000, text: text.into(), ..Default::default() };
        let custom = LyricsSet { sources: vec![Lyrics { lines: vec![line("mine")], sync: Sync::None, provider: Provider::LocalPlain, language: None, songwriters: vec![], unison: None }], ..Default::default() };
        let local = |_: &str, _: &LyricsSet| Some(Provider::LocalPlain);

        // Custom lyrics set before the download: written to it, file and tag.
        keep_custom_files(&audio, &file, "o", local, || Some(custom.clone()));
        assert_eq!(read_saved(&file).unwrap().set.sources[0].lines[0].text, "mine");
        let tagged = read_tags(&audio).unwrap().lyrics;
        assert!(tagged.as_deref().is_some_and(|l| l.contains("mine")), "{tagged:?}");

        // A look that failed part way and found nothing leaves them, file and tag.
        let failed = LyricsSet { incomplete: true, ..Default::default() };
        reset_files(&audio, &file, "o", &failed, local, || true).unwrap();
        assert_eq!(read_saved(&file).unwrap().set.sources[0].lines[0].text, "mine");
        assert!(read_tags(&audio).unwrap().lyrics.is_some_and(|l| l.contains("mine")));

        // A reset that a newer save came before leaves them.
        reset_files(&audio, &file, "o", &LyricsSet::default(), local, || false).unwrap();
        assert!(file.is_file());

        // Reset with nobody having lyrics: the saved ones go, the tag goes, the title stays.
        reset_files(&audio, &file, "o", &LyricsSet::default(), local, || true).unwrap();
        assert!(!file.exists());
        let tags = read_tags(&audio).unwrap();
        assert_eq!((tags.lyrics, tags.title.as_deref()), (None, Some("Song")));
        // Again, with nothing left to remove: fine.
        reset_files(&audio, &file, "o", &LyricsSet::default(), local, || true).unwrap();

        // Custom lyrics cleared meanwhile aren't put back.
        keep_custom_files(&audio, &file, "o", local, || None);
        assert!(!file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saved_lyrics_that_cant_be_removed_fail_the_reset() {
        let dir = std::env::temp_dir().join(format!("ytm-rs-lyrics-reset-error-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // A folder where the lyrics file should be: removing it as a file fails.
        let (audio, file) = (dir.join("song.mp3"), dir.join("lyrics").join("o.json"));
        std::fs::create_dir_all(file.join("inside")).unwrap();
        let none = |_: &str, _: &LyricsSet| None;
        assert!(reset_files(&audio, &file, "o", &LyricsSet::default(), none, || true).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
