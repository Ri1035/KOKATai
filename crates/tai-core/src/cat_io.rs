//! Category files (#207): the categories with their rules and folders, and what is sorted into them, as JSON to carry to
//! another computer. No recorded time. Importing only adds, see `cat_add.rs`.

use std::collections::{BTreeMap, HashMap, HashSet};

use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::cat_add::{folders_of, Adder, NewCategory, COLORS};
use crate::db::Db;
use crate::rules::{category_for, RuleKind, RuleSet};
use crate::{site_share, url, web};

const FORMAT: &str = "tai-categories";
const VERSION: u64 = 1;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct CategoryFile {
    format: String,
    version: u64,
    app_categories: Vec<AppEntry>,
    site_categories: Vec<SiteEntry>,
    /// Process name -> name of the category.
    apps: BTreeMap<String, String>,
    /// Domain -> name of the website category.
    sites: BTreeMap<String, String>,
    /// Domain -> name of the app category its time counts for.
    sites_in_app_categories: BTreeMap<String, String>,
    /// Windows sorted by their title.
    title_rules: Vec<TitleEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct AppEntry {
    name: String,
    color: String,
    icon: String,
    directory_match: bool,
    directories: Vec<String>,
    rules: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct SiteEntry {
    name: String,
    color: String,
    icon: String,
    rules: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct TitleEntry {
    /// Process name.
    app: String,
    title: String,
    /// "" = they count with the app, whatever wider rules say.
    category: String,
}

/// What an import added, or would add.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryImport {
    pub categories: usize,
    /// Rules and folders.
    pub rules: usize,
    /// Rules and folders another category here has already.
    pub skipped_rules: usize,
    /// Apps and websites that are in a category now.
    pub apps: usize,
    pub sites: usize,
    /// Websites that count for an app category now.
    pub mapped_sites: usize,
    /// Apps and websites that were in a category before.
    pub kept: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    #[error("not a category file")]
    Bad,
    #[error("a category file of a newer version")]
    Newer,
}

impl CategoryFile {
    pub fn parse(bytes: &[u8]) -> Result<Self, FileError> {
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let v: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| FileError::Bad)?;
        let version = v["Version"].as_u64().filter(|n| *n > 0 && v["Format"] == FORMAT).ok_or(FileError::Bad)?;
        // Before the rest is looked at: it may have another shape.
        if version > VERSION {
            return Err(FileError::Newer);
        }
        serde_json::from_value(v).map_err(|_| FileError::Bad)
    }

    pub fn to_text(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)? + "\n")
    }
}

/// The emoji of the category editor, as 1.x stores them.
const EMOJI: (&str, &str) = ("pack://application:,,,/Tai;component/Resources/Emoji/(", ").png");
const EMOJI_COUNT: u32 = 44;

/// `emoji:12` for an emoji; other icons are files of this computer and stay out.
fn icon_out(file: &str) -> String {
    let n = file.strip_prefix(EMOJI.0).and_then(|s| s.strip_suffix(EMOJI.1)).and_then(|n| n.parse::<u32>().ok());
    n.map(|n| format!("emoji:{n}")).unwrap_or_default()
}

fn icon_in(icon: &str) -> String {
    let n = icon.strip_prefix("emoji:").and_then(|n| n.parse().ok()).filter(|n| (1..=EMOJI_COUNT).contains(n)).unwrap_or(1);
    format!("{}{n}{}", EMOJI.0, EMOJI.1)
}

/// The colour goes into the style of the pages: anything else than `#rrggbb` and its kin becomes the `n`th fixed one.
fn color_in(color: &str, n: usize) -> String {
    let c = color.trim();
    let ok = c.strip_prefix('#').is_some_and(|h| matches!(h.len(), 3 | 4 | 6 | 8) && h.bytes().all(|b| b.is_ascii_hexdigit()));
    if ok { c.to_string() } else { COLORS[n % COLORS.len()].to_string() }
}

/// The categories of a file by name. One that is only mentioned gets a colour and the first emoji.
struct Named(HashMap<String, NewCategory>);

impl Named {
    fn new<'a>(all: impl Iterator<Item = (&'a String, &'a String, &'a String)>) -> Self {
        let mut out = HashMap::new();
        for (i, (name, color, icon)) in all.enumerate() {
            let name = name.trim();
            out.entry(name.to_string()).or_insert_with(|| NewCategory { name: name.into(), color: color_in(color, i), icon_file: icon_in(icon) });
        }
        Named(out)
    }

    /// None = no name.
    fn get(&mut self, name: &str) -> Option<NewCategory> {
        let name = name.trim();
        let n = self.0.len();
        let new = || NewCategory { name: name.into(), color: color_in("", n), icon_file: icon_in("") };
        (!name.is_empty()).then(|| self.0.entry(name.to_string()).or_insert_with(new).clone())
    }
}

fn pairs(c: &Connection, sql: &str) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    let mut s = c.prepare(sql)?;
    let mut rows = s.query([])?;
    while let Some(r) = rows.next()? {
        // Two rows of one name: the first is the one in use.
        out.entry(r.get(0)?).or_insert(r.get(1)?);
    }
    Ok(out)
}

pub fn export_categories(db: &Db) -> Result<CategoryFile> {
    let c = db.conn();
    let rules = |kind: RuleKind, id: i64| -> Result<Vec<String>> {
        let mut s = c.prepare_cached("SELECT Pattern FROM CategoryRuleModels WHERE Kind=?1 AND CategoryID=?2 ORDER BY ID")?;
        let v = s.query_map(params![kind.name(), id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    };
    let mut out = CategoryFile { format: FORMAT.into(), version: VERSION, ..Default::default() };
    let mut s = c.prepare(
        "SELECT ID, TRIM(Name), COALESCE(Color,''), COALESCE(IconFile,''), COALESCE(IsDirectoryMath,0)<>0, Directories
         FROM CategoryModels WHERE TRIM(COALESCE(Name,''))<>'' ORDER BY ID",
    )?;
    let mut rows = s.query([])?;
    while let Some(r) = rows.next()? {
        out.app_categories.push(AppEntry {
            name: r.get(1)?,
            color: r.get(2)?,
            icon: icon_out(&r.get::<_, String>(3)?),
            directory_match: r.get(4)?,
            directories: folders_of(r.get(5)?),
            rules: rules(RuleKind::App, r.get(0)?)?,
        });
    }
    let mut s = c.prepare(
        "SELECT ID, TRIM(Name), COALESCE(Color,''), COALESCE(IconFile,'') FROM WebSiteCategoryModels WHERE TRIM(COALESCE(Name,''))<>'' ORDER BY ID",
    )?;
    let mut rows = s.query([])?;
    while let Some(r) = rows.next()? {
        out.site_categories.push(SiteEntry {
            name: r.get(1)?,
            color: r.get(2)?,
            icon: icon_out(&r.get::<_, String>(3)?),
            rules: rules(RuleKind::Site, r.get(0)?)?,
        });
    }
    out.apps = pairs(
        &c,
        "SELECT i.Name, TRIM(c.Name) FROM AppModels i JOIN CategoryModels c ON c.ID=i.CategoryID
         WHERE COALESCE(i.Name,'')<>'' AND TRIM(COALESCE(c.Name,''))<>'' ORDER BY i.ID",
    )?;
    out.sites = pairs(
        &c,
        "SELECT i.Domain, TRIM(c.Name) FROM WebSiteModels i JOIN WebSiteCategoryModels c ON c.ID=i.CategoryID
         WHERE COALESCE(i.Domain,'')<>'' AND TRIM(COALESCE(c.Name,''))<>'' ORDER BY i.ID",
    )?;
    out.sites_in_app_categories = pairs(
        &c,
        "SELECT i.Domain, TRIM(c.Name) FROM SiteAppCategoryModels m JOIN WebSiteModels i ON i.ID=m.SiteID JOIN CategoryModels c ON c.ID=m.CategoryID
         WHERE COALESCE(i.Domain,'')<>'' AND TRIM(COALESCE(c.Name,''))<>'' ORDER BY i.ID",
    )?;
    let mut s = c.prepare(
        "SELECT r.Process, r.Pattern, TRIM(COALESCE(c.Name,'')) FROM CategoryRuleModels r LEFT JOIN CategoryModels c ON c.ID=r.CategoryID
         WHERE r.Kind='title' AND r.Process<>'' AND (r.CategoryID=0 OR TRIM(COALESCE(c.Name,''))<>'') ORDER BY r.ID",
    )?;
    let mut rows = s.query([])?;
    while let Some(r) = rows.next()? {
        out.title_rules.push(TitleEntry { app: r.get(0)?, title: r.get(1)?, category: r.get(2)? });
    }
    Ok(out)
}

/// Add what is in the file, all or nothing. An app or website that was never used gets a row without time, so it is
/// sorted when it is. `dry_run`: change nothing, only count.
pub fn import_categories(db: &Db, f: &CategoryFile, dry_run: bool) -> Result<CategoryImport> {
    let mut out = CategoryImport::default();
    let mut c = db.conn();
    let tx = c.transaction()?;
    let mut to = Adder::new(&tx)?;
    let mut app_cats = Named::new(f.app_categories.iter().map(|x| (&x.name, &x.color, &x.icon)));
    let mut site_cats = Named::new(f.site_categories.iter().map(|x| (&x.name, &x.color, &x.icon)));

    for x in &f.app_categories {
        let Some(cat) = app_cats.get(&x.name) else { continue };
        to.category(RuleKind::App, &cat)?;
        for p in &x.rules {
            to.rule(RuleKind::App, &cat, p)?;
        }
        for d in &x.directories {
            to.folder(&cat, d, x.directory_match)?;
        }
    }
    for x in &f.site_categories {
        let Some(cat) = site_cats.get(&x.name) else { continue };
        to.category(RuleKind::Site, &cat)?;
        for p in &x.rules {
            to.rule(RuleKind::Site, &cat, p)?;
        }
    }

    for (name, cat) in &f.apps {
        let Some(cat) = app_cats.get(cat).filter(|_| !name.trim().is_empty()) else { continue };
        let known = tx.query_row("SELECT ID FROM AppModels WHERE Name=?1 ORDER BY ID LIMIT 1", [name], |r| r.get(0)).optional()?;
        let id = match known {
            Some(id) => id,
            None => {
                tx.execute("INSERT INTO AppModels (Name, Alias, Description, File, CategoryID, IconFile, TotalTime) VALUES (?1,'','','',0,'',0)", [name])?;
                tx.last_insert_rowid()
            }
        };
        let done = to.sort(RuleKind::App, id, &cat)?;
        *(if done { &mut out.apps } else { &mut out.kept }) += 1;
    }

    // What the file says about a new website goes before what its main domain or the rules here would give it.
    let site = |domain: &str| -> Result<i64> {
        if let Some(id) = web::find_site(&tx, domain)? {
            return Ok(id);
        }
        let category = if f.sites.contains_key(domain) { 0 } else { category_for(&tx, RuleKind::Site, domain, "") };
        let id = web::insert_site(&tx, domain, category)?;
        if !f.sites_in_app_categories.contains_key(domain) {
            site_share::inherit(&tx, id, domain)?;
        }
        Ok(id)
    };
    for (domain, cat) in &f.sites {
        let Some(cat) = site_cats.get(cat).filter(|_| is_domain(domain)) else { continue };
        let done = to.sort(RuleKind::Site, site(domain)?, &cat)?;
        *(if done { &mut out.sites } else { &mut out.kept }) += 1;
    }
    for (domain, cat) in &f.sites_in_app_categories {
        let Some(cat) = app_cats.get(cat).filter(|_| is_domain(domain)) else { continue };
        out.mapped_sites += to.count_site_in(site(domain)?, &cat)? as usize;
    }

    for x in &f.title_rules {
        to.window_rule(&x.app, &x.title, app_cats.get(&x.category).as_ref())?;
    }

    (out.categories, out.rules, out.skipped_rules) = (to.created, to.added, to.skipped);
    if dry_run {
        return Ok(out); // dropping the transaction takes everything back
    }
    drop(to);
    tx.commit()?;
    drop(c);
    db.apps_changed();
    db.web_changed();
    db.titles_changed();
    log::info!("categories imported: {out:?}");
    Ok(out)
}

/// As websites are stored: no scheme, no path.
fn is_domain(s: &str) -> bool {
    !s.trim().is_empty() && url::domain(s) == s
}

struct StarterSpec {
    zh: &'static str,
    en: &'static str,
    color: &'static str,
    icon: &'static str,
    /// Legacy v2.0/v2.1 starter category names (zh & en) that consolidate into this 5-category bucket on overwrite.
    legacy: &'static [&'static str],
    rules: &'static [&'static str],
}

/// 5 streamlined default App categories covering local workstation + mainstream CN/Global desktop software.
const STARTER_APP_CATS: &[StarterSpec] = &[
    StarterSpec {
        zh: "开发与 AI",
        en: "Dev & AI",
        color: "#5886f2",
        icon: "emoji:1",
        legacy: &["开发", "Development"],
        rules: &[
            // IDEs, code editors & dev suites
            "code*", "cursor*", "windsurf*", "antigravity*", "trae*", "*trae*", "idea*", "pycharm*",
            "webstorm*", "goland*", "clion*", "rider*", "datagrip*", "phpstorm*", "rubymine*",
            "androidstudio*", "studio64", "devenv", "zed*", "kiro*", "sublime_text", "notepad++",
            "hx", "nvim*", "vim*", "gvim", "emacs*", "hbuilderx*", "devcpp*", "qtcreator*",
            "wechatdevtools*", "*微信开发者工具*", "godot*", "unity*", "unrealeditor*",
            // Terminals & SSH
            "windowsterminal", "wt", "powershell", "pwsh", "cmd", "alacritty", "wezterm*",
            "warp*", "tabby*", "mobaxterm*", "xshell*", "xftp*", "finalshell*", "electerm*",
            "putty*", "winscp*", "termius*",
            // Git, API, DB, containers & network debugging
            "git*", "gh", "fork", "sourcetree*", "githubdesktop", "tortoisegit*",
            "postman*", "apifox*", "hoppscotch*", "insomnia*", "bruno*",
            "docker*", "orbstack*", "dbeaver*", "navicat*", "tableplus*", "heidisql*",
            "datastudio*", "mongodbcompass*", "redis*", "wireshark*", "fiddler*", "charles*",
            // AI agents & local LLM clients
            "deepseek*", "claude*", "chatgpt*", "gemini*", "doubao*", "accio*", "qclaw*", "*qclaw*",
            "workbuddy*", "hermes*", "cherry*", "chatbox*", "ollama*", "lmstudio*", "jan",
            "anythingllm*", "todeskai*", "ima.copilot*", "wps 灵犀*", "amazon quick*",
            "koka*", "workbench*",
        ],
    },
    StarterSpec {
        zh: "办公与创作",
        en: "Work & Create",
        color: "#d36d00",
        icon: "emoji:4",
        legacy: &["办公", "设计", "Office", "Design"],
        rules: &[
            // Office suites, docs, spreadsheets, presentations
            "wps*", "et", "wpp", "winword", "excel", "powerpnt", "onenote", "msaccess", "mspub",
            "visio", "winproj", "soffice*", "libreoffice*", "notepad",
            // Notes, knowledge bases, PDF & research
            "obsidian", "notion*", "typora", "logseq", "siyuan*", "joplin*", "evernote*", "yinxiang*",
            "xmind*", "mindmaster*", "draw.io*", "acrobat", "foxit*", "sumatrapdf", "cajviewer*",
            "zotero*", "mendeley*", "endnote*", "yuque*", "ticktick*", "dida*", "todoist*",
            "anki*", "calibre*", "koodo*",
            // Cloud storage
            "baidunetdisk*", "aliyundrive*", "alipan*", "quark*", "115*", "onedrive", "dropbox*",
            // Design, 3D, video, audio & creative tools
            "photoshop*", "illustrator*", "indesign*", "lightroom*", "premiere*", "afterfx*",
            "audition*", "animate*", "adobe media encoder*", "affinity*", "figma*", "sketch*",
            "blender*", "cinema 4d*", "maya*", "3dsmax*", "zbrush*", "houdini*", "substance*",
            "davinci*", "resolve", "jianying*", "*剪映*", "capcut*", "obs*", "streamlabs*",
            "pixso*", "mastergo*", "aseprite", "krita", "gimp*", "inkscape*", "canva*",
            "audacity", "fl64*", "ableton*", "reaper*", "cubase*", "logic*", "photos",
            "*woc studio*",
        ],
    },
    StarterSpec {
        zh: "浏览与沟通",
        en: "Browser & Chat",
        color: "#37a643",
        icon: "emoji:3",
        legacy: &["浏览", "沟通", "Browser", "Communication"],
        rules: &[
            // Web browsers
            "chrome", "msedge", "firefox", "brave", "arc", "vivaldi", "opera*", "zen",
            "ego*", "360se", "360chrome*", "qqbrowser", "sogouexplorer", "centbrowser*",
            "thorium*", "waterfox*", "librewolf*", "floorp*", "yandex",
            // Instant messaging, meetings & email
            "weixin", "wechat*", "wxwork*", "qq", "tim", "feishu*", "lark*", "dingtalk*",
            "slack", "discord*", "telegram*", "teams*", "ms-teams*", "zoom*", "wemeet*",
            "tencentmeeting*", "skype*", "whatsapp*", "signal*", "line*",
            "outlook*", "olk", "thunderbird", "foxmail", "mailmaster*", "spark*",
        ],
    },
    StarterSpec {
        zh: "影音娱乐",
        en: "Games & Media",
        color: "#e15955",
        icon: "emoji:6",
        legacy: &["影音娱乐", "娱乐", "Media & Games", "Entertainment"],
        rules: &[
            // Game platforms, launchers, emulators & anti-cheat helpers
            "steam*", "epicgames*", "wegame*", "battle.net*", "ubisoft*", "ead*", "gog*",
            "playnite*", "riotclient*", "hyp", "*米哈游*", "mumu*", "*模拟器*",
            "ldplayer*", "bluestacks*", "nox*", "nrc_launcher*", "df_launcher*", "*launcher*",
            "zfgamebrowser*", "ace-*",
            // Games & Unreal shipping executables
            "*-win64-shipping", "*-win32-shipping", "*洛克王国*", "*三角洲*",
            "zenless*", "yuanshen*", "genshin*", "starrail*", "honkai*", "wuthering*",
            "deltaforce*", "minecraft*", "javaw", "roblox*", "league*", "valorant*",
            "cs2", "dota2", "pubg*", "naraka*", "b1-win64-shipping", "eldenring",
            "cyberpunk2077", "bg3*", "palworld*", "terraria", "stardew*", "hades*",
            // Music, video players & live streaming
            "cloudmusic*", "qqmusic*", "kugou*", "kuwo*", "spotify*", "applemusic*", "foobar2000*",
            "yesplaymusic*", "lx-music*", "potplayer*", "vlc", "mpv", "iina*", "mpc-*", "kodi*",
            "bilibili*", "douyu*", "huya*", "iqiyi*", "youku*", "qqlive*", "tenvideo*", "douyin*",
        ],
    },
    StarterSpec {
        zh: "系统与工具",
        en: "System & Tools",
        color: "#00a388",
        icon: "emoji:7",
        legacy: &["工具", "系统", "Utilities", "System"],
        rules: &[
            // Windows shell, settings & system utilities
            "explorer", "taskmgr", "systemsettings", "control", "mmc", "regedit", "perfmon",
            "winstore*", "screenclipping*", "snippingtool*", "mspaint", "calc*", "time",
            "kokatai", "tai",
            // Search, launcher, clipboard & screenshot tools
            "everything*", "snipaste", "pixpin", "sharex", "flameshot*", "utools*",
            "powertoys*", "listary*", "wox*", "flow.launcher*", "ditto*", "copyq*",
            "quicklook*", "seer*", "spacesniffer*", "wiztree*", "treesize*",
            // Archives, downloaders & uninstallers
            "7zfm", "7zg", "winrar", "bandizip*", "peazip*", "thunder*", "*迅雷*",
            "motrix*", "idm*", "fdm*", "qbittorrent*", "aria2*", "neatdm*",
            "geek*", "bcuninstaller*", "hibitsuninstaller*", "dism++*",
            // Proxy & networking
            "clash*", "v2ray*", "mihomo*", "flclash*", "sing-box*", "hiddify*", "nekoray*",
            "shadowsocks*", "tailscale*", "zerotier*", "wireguard*",
            // Remote desktop & virtualization
            "gameviewer*", "*uu远程*", "todesk*", "sunlogin*", "oray*", "anydesk*", "teamviewer*",
            "rustdesk*", "parsec*", "moonlight*", "mstsc", "msrdc", "vmde*", "vmware*", "virtualbox*",
            // Security, input methods & hardware drivers
            "hrupdate*", "hips*", "sysclean*", "leakrepair*", "*火绒*", "360tray*", "qqpctray*",
            "ifly*", "*讯飞*", "sogou*", "rime*", "weasel*",
            "nvidia*", "nvcontainer*", "amd*", "radeon*", "lghub*", "logi*", "razer*",
            "armourycrate*", "legion*", "tubawinui*", "hwinfo*", "cpuz*", "gpuz*", "msiafterburner*",
            "un_a", "un", "*setup*", "*installer*",
        ],
    },
];

/// 5 streamlined default Website categories; every domain uses `*.domain` so root and all subdomains match.
const STARTER_SITE_CATS: &[StarterSpec] = &[
    StarterSpec {
        zh: "开发与 AI",
        en: "Dev & AI",
        color: "#5886f2",
        icon: "emoji:1",
        legacy: &["开发与 AI", "Dev & AI"],
        rules: &[
            // Code hosting, docs, package registries & dev communities
            "*.github.com", "*.github.io", "*.githubusercontent.com", "*.gitlab.com", "*.gitee.com",
            "*.bitbucket.org", "*.stackoverflow.com", "*.stackexchange.com", "*.npmjs.com",
            "*.pypi.org", "*.crates.io", "*.docs.rs", "*.pkg.go.dev", "*.developer.mozilla.org",
            "*.w3schools.com", "*.juejin.cn", "*.csdn.net", "*.cnblogs.com", "*.segmentfault.com",
            "*.oschina.net", "*.v2ex.com", "*.linux.do", "*.leetcode.cn", "*.leetcode.com",
            "*.nowcoder.com", "*.luogu.com.cn", "*.codepen.io", "*.codesandbox.io", "*.stackblitz.com",
            "*.replit.com", "*.p5js.org", "*.htmlonline.org",
            // Cloud & hosting platforms
            "*.vercel.com", "*.netlify.com", "*.cloudflare.com", "*.pages.dev", "*.workers.dev",
            "*.aliyun.com", "*.cloud.tencent.com", "*.huaweicloud.com", "*.volcengine.com",
            "*.aws.amazon.com", "*.azure.com", "*.console.cloud.google.com", "*.railway.app", "*.render.com",
            // AI assistants, models & developer platforms
            "*.huggingface.co", "*.modelscope.cn", "*.kaggle.com", "*.colab.research.google.com",
            "*.chatgpt.com", "*.openai.com", "*.claude.ai", "*.anthropic.com", "*.gemini.google.com",
            "*.aistudio.google.com", "*.antigravity.google.com", "*.deepseek.com", "*.doubao.com",
            "*.doubao.link", "*.kimi.com", "*.moonshot.cn", "*.grok.com", "*.x.ai", "*.perplexity.ai",
            "*.poe.com", "*.coze.cn", "*.coze.com", "*.tongyi.aliyun.com", "*.qwen.ai",
            "*.yuanbao.tencent.com", "*.hunyuan.tencent.com", "*.chatglm.cn", "*.zhipuai.cn",
            "*.minimax.io", "*.hailuoai.com", "*.trae.cn", "*.trae.ai", "*.cursor.com",
            "*.workbuddy.cn", "*.noedgeai.com", "*.antdigital.com",
            // Local dev servers
            "localhost", "127.0.0.1", "0.0.0.0",
        ],
    },
    StarterSpec {
        zh: "学习与办公",
        en: "Study & Work",
        color: "#d36d00",
        icon: "emoji:4",
        legacy: &["办公与文档", "Docs & Cloud"],
        rules: &[
            // Education, MOOCs & academic research
            "*.edu.cn", "*.edu", "*.chaoxing.com", "*.icourse163.org", "*.xuetangx.com",
            "*.zhihuishu.com", "*.coursera.org", "*.edx.org", "*.udemy.com", "*.khanacademy.org",
            "*.cnki.net", "*.wanfangdata.com.cn", "*.cqvip.com", "*.scholar.google.com",
            "*.arxiv.org", "*.pubmed.ncbi.nlm.nih.gov", "*.researchgate.net", "*.semanticscholar.org",
            "*.pubscholar.cn", "*.superlib.com", "*.sciencedirect.com", "*.springer.com",
            "*.ieee.org", "*.acm.org", "*.overleaf.com", "*.kaiyi.cool",
            // Docs, collaboration, project management & mail
            "*.docs.google.com", "*.drive.google.com", "*.sheets.google.com", "*.slides.google.com",
            "*.mail.google.com", "*.calendar.google.com", "*.one.google.com",
            "*.outlook.live.com", "*.outlook.office.com", "*.office.com", "*.microsoft365.com",
            "*.sharepoint.com", "*.mail.qq.com", "*.mail.163.com", "*.mail.126.com",
            "*.notion.so", "*.notion.site", "*.yuque.com", "*.kdocs.cn", "*.wps.cn",
            "*.feishu.cn", "*.larksuite.com", "*.dingtalk.com", "*.docs.qq.com", "*.shimo.im",
            "*.wolai.com", "*.flowus.cn", "*.mubu.com", "*.processon.com", "*.boardmix.cn",
            "*.miro.com", "*.trello.com", "*.linear.app", "*.jira.com", "*.atlassian.net",
            // Translation & cloud drives
            "*.deepl.com", "*.fanyi.baidu.com", "*.translate.google.com", "*.youdao.com",
            "*.pan.baidu.com", "*.alipan.com", "*.pan.quark.cn", "*.123pan.com", "*.123912.com",
            "*.dropbox.com", "*.onedrive.live.com",
        ],
    },
    StarterSpec {
        zh: "检索与资讯",
        en: "Search & News",
        color: "#0097d2",
        icon: "emoji:2",
        legacy: &["检索与资讯", "Search & Info"],
        rules: &[
            // Search engines & wikis
            "*.google.com", "*.bing.com", "*.baidu.com", "*.duckduckgo.com", "*.sogou.com",
            "*.so.com", "*.yandex.com", "*.wikipedia.org", "*.baike.baidu.com", "*.moegirl.org.cn",
            "*.fgo.wiki", "*.hiwiki.org", "*.fandom.com", "*.wiki.biligame.com",
            // Tech, news, Q&A & reading
            "*.zhihu.com", "*.quora.com", "*.36kr.com", "*.sspai.com", "*.ithome.com",
            "*.ifanr.com", "*.huxiu.com", "*.jiqizhixin.com", "*.qbitai.com", "*.news.ycombinator.com",
            "*.techcrunch.com", "*.theverge.com", "*.arstechnica.com", "*.medium.com", "*.substack.com",
            "*.toutiao.com", "*.thepaper.cn", "*.qq.com", "*.sina.com.cn", "*.163.com",
            "*.sohu.com", "*.ifeng.com", "*.bbc.com", "*.reuters.com", "*.nytimes.com",
            "*.mp.weixin.qq.com", "*.douban.com",
        ],
    },
    StarterSpec {
        zh: "影音与社交",
        en: "Media & Social",
        color: "#e15955",
        icon: "emoji:6",
        legacy: &["影音与社交", "视频影音", "Media & Social"],
        rules: &[
            // Video & streaming
            "*.bilibili.com", "*.youtube.com", "*.youtu.be", "*.douyin.com", "*.iesdouyin.com",
            "*.tiktok.com", "*.kuaishou.com", "*.twitch.tv", "*.douyu.com", "*.huya.com",
            "*.iqiyi.com", "*.youku.com", "*.v.qq.com", "*.mgtv.com", "*.netflix.com",
            "*.disneyplus.com", "*.primevideo.com", "*.vimeo.com", "*.acfun.cn",
            // Music & podcasts
            "*.music.163.com", "*.y.qq.com", "*.kugou.com", "*.kuwo.com", "*.spotify.com",
            "*.music.apple.com", "*.soundcloud.com", "*.xiaoyuzhoufm.com", "*.ximalaya.com",
            // Social networks, forums & gaming communities
            "*.weibo.com", "*.xiaohongshu.com", "*.reddit.com", "*.x.com", "*.twitter.com",
            "*.instagram.com", "*.facebook.com", "*.threads.net", "*.bsky.app",
            "*.discord.com", "*.telegram.org", "*.tieba.baidu.com", "*.nga.cn",
            "*.mihoyo.com", "*.hoyolab.com", "*.steampowered.com", "*.steamcommunity.com",
            "*.epicgames.com", "*.taptap.cn", "*.pixiv.net", "*.lofter.com",
        ],
    },
    StarterSpec {
        zh: "设计与工具",
        en: "Design & Tools",
        color: "#be62c4",
        icon: "emoji:5",
        legacy: &["设计灵感", "购物与生活", "Design", "Shopping & Life"],
        rules: &[
            // Design, creative AI & visual inspiration
            "*.figma.com", "*.dribbble.com", "*.behance.net", "*.canva.com", "*.canva.cn",
            "*.huaban.com", "*.zcool.com.cn", "*.pinterest.com", "*.iconfont.cn",
            "*.unsplash.com", "*.pexels.com", "*.pixabay.com", "*.freepik.com",
            "*.framer.com", "*.webflow.com", "*.awwwards.com", "*.mobbin.com",
            "*.mastergo.com", "*.js.design", "*.pixso.cn", "*.gaoding.com", "*.chuangkit.com",
            "*.lovart.ai", "*.muse.ai", "*.midjourney.com", "*.civitai.com", "*.liblib.art",
            "*.kivicube.com", "*.motionsites.ai", "*.noomoagency.com", "*.index-tts2.org",
            // Online utilities & converters
            "*.novatools.cn", "*.toolhelper.cn", "*.online-convert.com", "*.ilovepdf.com",
            "*.tinypng.com", "*.remove.bg", "*.img101.com", "*.meoo.com", "*.acctoken.com",
            // E-commerce, travel, finance & life services
            "*.taobao.com", "*.tmall.com", "*.jd.com", "*.pinduoduo.com", "*.suning.com",
            "*.amazon.com", "*.amazon.cn", "*.ebay.com", "*.smzdm.com", "*.goofish.com",
            "*.meituan.com", "*.dianping.com", "*.ele.me", "*.ctrip.com", "*.12306.cn",
            "*.amap.com", "*.map.baidu.com", "*.alipay.com", "*.paypal.com",
            "*.eastmoney.com", "*.xueqiu.com", "*.gov.cn",
        ],
    },
];

/// Add built-in 5-category starter packs and wildcard rules in the current UI language, sorting uncategorized
/// items (and keeping existing categories/items untouched). `dry_run`: preview counts only.
pub fn apply_starter_categories(db: &Db, dry_run: bool) -> Result<CategoryImport> {
    apply_starter_categories_with(db, dry_run, false)
}

/// One-time v2.2 migration: consolidates legacy 7/6 starter categories into the 5-category model and
/// re-classifies existing apps and websites with the expanded rule set. Never runs twice on the same database.
pub fn migrate_starter_v22(db: &Db) -> Result<Option<CategoryImport>> {
    if db.meta_get("starter_rev")?.as_deref() == Some("v2.2") {
        return Ok(None);
    }
    let res = apply_starter_categories_with(db, false, true)?;
    db.meta_set("starter_rev", "v2.2")?;
    log::info!("v2.2 starter categories migration complete: {res:?}");
    Ok(Some(res))
}

/// Apply the 5-category starter pack and expanded rules.
/// When `overwrite` is true, legacy starter categories are consolidated into the 5 categories, starter rules
/// are refreshed without conflicts, and all matching apps/sites are re-sorted into their winning category.
pub fn apply_starter_categories_with(db: &Db, dry_run: bool, overwrite: bool) -> Result<CategoryImport> {
    let zh = crate::i18n::lang().code().starts_with("zh");
    let mut out = CategoryImport::default();
    let mut c = db.conn();
    let tx = c.transaction()?;

    // Track target starter category IDs and consolidate legacy starter categories on overwrite.
    let mut starter_app_ids: HashMap<&'static str, i64> = HashMap::new();
    let mut starter_site_ids: HashMap<&'static str, i64> = HashMap::new();
    let mut prev_starter_rules: HashSet<(String, i64, String)> = HashSet::new();

    let snapshot_rules = |tx: &Connection, kind: RuleKind, ids: &HashMap<&'static str, i64>| -> Result<HashSet<(String, i64, String)>> {
        let mut set = HashSet::new();
        let mut s = tx.prepare("SELECT CategoryID, Pattern FROM CategoryRuleModels WHERE Kind=?1")?;
        let id_set: HashSet<i64> = ids.values().copied().collect();
        let mut rows = s.query([kind.name()])?;
        while let Some(r) = rows.next()? {
            let cid: i64 = r.get(0)?;
            if id_set.contains(&cid) {
                let pat: String = r.get(1)?;
                set.insert((kind.name().to_string(), cid, pat.trim().to_lowercase()));
            }
        }
        Ok(set)
    };

    let ensure_and_consolidate = |tx: &Connection,
                                  kind: RuleKind,
                                  specs: &[StarterSpec],
                                  out_created: &mut usize,
                                  ids: &mut HashMap<&'static str, i64>,
                                  prev_rules: &mut HashSet<(String, i64, String)>|
     -> Result<()> {
        let mut to = Adder::new(tx)?;
        for (i, s) in specs.iter().enumerate() {
            let target_name = if zh { s.zh } else { s.en };
            let cat = NewCategory {
                name: target_name.to_string(),
                color: color_in(s.color, i),
                icon_file: icon_in(s.icon),
            };
            if let Some(id) = to.category(kind, &cat)? {
                ids.insert(s.zh, id);
            }
        }
        *out_created += to.created;
        drop(to);

        if overwrite {
            prev_rules.extend(snapshot_rules(tx, kind, ids)?);
            for s in specs {
                let target_name = if zh { s.zh } else { s.en };
                let Some(&target_id) = ids.get(s.zh) else { continue };
                for &legacy_name in s.legacy {
                    if legacy_name.eq_ignore_ascii_case(target_name) {
                        continue;
                    }
                    let old_id: Option<i64> = tx
                        .query_row(
                            &format!("SELECT ID FROM {} WHERE TRIM(Name)=?1 ORDER BY ID LIMIT 1", kind.categories()),
                            [legacy_name],
                            |r| r.get(0),
                        )
                        .optional()?;
                    let Some(old_id) = old_id.filter(|&id| id != target_id) else { continue };
                    tx.execute(&format!("UPDATE {} SET CategoryID=?1 WHERE CategoryID=?2", kind.items()), params![target_id, old_id])?;
                    if kind == RuleKind::App {
                        tx.execute("UPDATE SiteAppCategoryModels SET CategoryID=?1 WHERE CategoryID=?2", params![target_id, old_id])?;
                        tx.execute("UPDATE CategoryRuleModels SET CategoryID=?1 WHERE Kind='title' AND CategoryID=?2", params![target_id, old_id])?;
                    }
                    tx.execute("DELETE FROM CategoryRuleModels WHERE Kind=?1 AND CategoryID=?2", params![kind.name(), old_id])?;
                    tx.execute(&format!("DELETE FROM {} WHERE ID=?1", kind.categories()), [old_id])?;
                }
            }
            // Clear stale starter-owned rules so refreshed rules install cleanly without cross-category collisions.
            for &id in ids.values() {
                tx.execute("DELETE FROM CategoryRuleModels WHERE Kind=?1 AND CategoryID=?2", params![kind.name(), id])?;
            }
        }
        Ok(())
    };

    ensure_and_consolidate(&tx, RuleKind::App, STARTER_APP_CATS, &mut out.categories, &mut starter_app_ids, &mut prev_starter_rules)?;
    ensure_and_consolidate(&tx, RuleKind::Site, STARTER_SITE_CATS, &mut out.categories, &mut starter_site_ids, &mut prev_starter_rules)?;

    {
        let mut to = Adder::new(&tx)?;
        let add_rules = |to: &mut Adder<'_>, kind: RuleKind, specs: &[StarterSpec]| -> Result<()> {
            for (i, s) in specs.iter().enumerate() {
                let cat = NewCategory {
                    name: (if zh { s.zh } else { s.en }).to_string(),
                    color: color_in(s.color, i),
                    icon_file: icon_in(s.icon),
                };
                for p in s.rules {
                    to.rule(kind, &cat, p)?;
                }
            }
            Ok(())
        };
        add_rules(&mut to, RuleKind::App, STARTER_APP_CATS)?;
        add_rules(&mut to, RuleKind::Site, STARTER_SITE_CATS)?;
        if overwrite {
            let mut after_rules = snapshot_rules(&tx, RuleKind::App, &starter_app_ids)?;
            after_rules.extend(snapshot_rules(&tx, RuleKind::Site, &starter_site_ids)?);
            out.rules = after_rules.difference(&prev_starter_rules).count();
        } else {
            out.rules = to.added;
        }
        out.skipped_rules = to.skipped;
    }

    if !overwrite {
        let kept_apps: i64 = tx.query_row(
            "SELECT COUNT(*) FROM AppModels WHERE COALESCE(CategoryID,0) IN (SELECT ID FROM CategoryModels)",
            [],
            |r| r.get(0),
        )?;
        let kept_sites: i64 = tx.query_row(
            "SELECT COUNT(*) FROM WebSiteModels WHERE COALESCE(CategoryID,0) IN (SELECT ID FROM WebSiteCategoryModels)",
            [],
            |r| r.get(0),
        )?;
        out.kept = (kept_apps + kept_sites).max(0) as usize;
    }

    let app_rules = RuleSet::load(&tx, RuleKind::App, None)?;
    let app_sql = if overwrite {
        "SELECT ID, COALESCE(Name,''), COALESCE(Description,''), COALESCE(File,''), COALESCE(CategoryID,0) FROM AppModels".to_string()
    } else {
        format!(
            "SELECT ID, COALESCE(Name,''), COALESCE(Description,''), COALESCE(File,''), COALESCE(CategoryID,0) FROM AppModels WHERE {}",
            RuleKind::App.unsorted()
        )
    };
    let app_rows: Vec<(i64, String, String, String, i64)> = {
        let mut s = tx.prepare(&app_sql)?;
        let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<rusqlite::Result<_>>()?;
        r
    };
    for (id, name, desc, file, cur_cat) in app_rows {
        if let Some(hit) = app_rules.best_app_with_desc(&name, &desc, &file) {
            if hit.category_id > 0 && hit.category_id != cur_cat {
                tx.execute("UPDATE AppModels SET CategoryID=?1 WHERE ID=?2", params![hit.category_id, id])?;
                out.apps += 1;
            }
        }
    }

    let site_rules = RuleSet::load(&tx, RuleKind::Site, None)?;
    let site_sql = if overwrite {
        "SELECT ID, COALESCE(Domain,''), COALESCE(CategoryID,0) FROM WebSiteModels".to_string()
    } else {
        format!(
            "SELECT ID, COALESCE(Domain,''), COALESCE(CategoryID,0) FROM WebSiteModels WHERE {}",
            RuleKind::Site.unsorted()
        )
    };
    let site_rows: Vec<(i64, String, i64)> = {
        let mut s = tx.prepare(&site_sql)?;
        let r = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        r
    };
    for (id, domain, cur_cat) in site_rows {
        if let Some(hit) = site_rules.best_site(&domain) {
            if hit.category_id > 0 && hit.category_id != cur_cat {
                tx.execute("UPDATE WebSiteModels SET CategoryID=?1 WHERE ID=?2", params![hit.category_id, id])?;
                out.sites += 1;
            }
        }
    }

    if dry_run {
        return Ok(out);
    }
    tx.commit()?;
    drop(c);
    db.apps_changed();
    db.web_changed();
    db.titles_changed();
    log::info!("starter categories applied (overwrite={overwrite}): {out:?}");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Category, WebCategory};

    fn emoji(n: u32) -> String {
        icon_in(&format!("emoji:{n}"))
    }

    fn app_cat(db: &Db, name: &str, rules: &[&str], dirs: &[&str]) -> i64 {
        let rules: Vec<String> = rules.iter().map(|s| s.to_string()).collect();
        let cat = Category {
            name: name.into(),
            color: "#3b82f6".into(),
            icon_file: emoji(12),
            is_directory_match: !dirs.is_empty(),
            directories: dirs.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        };
        db.save_category(&cat, Some(&rules), &[]).unwrap().id
    }

    fn site_cat(db: &Db, name: &str, color: &str, rules: &[&str]) -> i64 {
        let rules: Vec<String> = rules.iter().map(|s| s.to_string()).collect();
        let cat = WebCategory { name: name.into(), color: color.into(), icon_file: emoji(3), ..Default::default() };
        db.save_web_category(&cat, Some(&rules), &[]).unwrap().id
    }

    fn app(db: &Db, name: &str, cat: i64) -> i64 {
        let id = db.ensure_app(name, "", "", "").unwrap().id;
        db.set_app_category(&[id], cat).unwrap();
        id
    }

    fn site(db: &Db, domain: &str, cat: i64) -> i64 {
        let at = crate::db::parse_dt("2026-01-05 10:00:00").unwrap();
        db.record_web_duration(&format!("https://{domain}/x"), "", 60, at).unwrap();
        let id = web::find_site(&db.conn(), domain).unwrap().unwrap();
        db.set_site_category(&[id], cat).unwrap();
        id
    }

    /// Work with Code and a folder, Games; Video with a rule; github.com counts for Work, some windows of Code for Games.
    fn full() -> Db {
        let db = Db::open_in_memory().unwrap();
        let work = app_cat(&db, "Work", &["devenv*", "*\\JetBrains\\*"], &["D:\\Dev", "E:\\Src"]);
        let games = app_cat(&db, "Games", &[], &[]);
        let video = site_cat(&db, "Video", "#ef4444", &["*.bilibili.com"]);
        let code = app(&db, "Code", work);
        db.save_window_rule(None, code, "*fun*", games).unwrap();
        db.save_window_rule(None, code, "fun.rs", 0).unwrap();
        app(&db, "alone", 0);
        site(&db, "www.bilibili.com", video);
        let github = site(&db, "github.com", 0);
        db.set_app_category_members(&[], &[github], work).unwrap();
        db
    }

    fn dump(db: &Db) -> String {
        let c = db.conn();
        let mut out = String::new();
        for t in ["AppModels", "WebSiteModels", "CategoryModels", "WebSiteCategoryModels", "CategoryRuleModels", "SiteAppCategoryModels"] {
            let mut s = c.prepare(&format!("SELECT * FROM {t} ORDER BY 1")).unwrap();
            let n = s.column_count();
            let mut rows = s.query([]).unwrap();
            while let Some(r) = rows.next().unwrap() {
                out += &format!("{t} {:?}\n", (0..n).map(|i| r.get::<_, rusqlite::types::Value>(i).unwrap()).collect::<Vec<_>>());
            }
        }
        out
    }

    fn parse(text: &str) -> CategoryFile {
        CategoryFile::parse(text.as_bytes()).unwrap()
    }

    #[test]
    fn round_trip() {
        let file = export_categories(&full()).unwrap();
        let text = file.to_text().unwrap();
        for part in [r#""Format": "tai-categories""#, r#""Version": 1"#, r#""Icon": "emoji:12""#, r#""DirectoryMatch": true"#, r#""SitesInAppCategories": {"#] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert!(!text.contains("alone"));
        assert_eq!(file.title_rules.iter().map(|x| (x.title.as_str(), x.category.as_str())).collect::<Vec<_>>(), [("*fun*", "Games"), ("fun.rs", "")]);
        let new = Db::open_in_memory().unwrap();
        assert_eq!(
            import_categories(&new, &parse(&text), false).unwrap(),
            CategoryImport { categories: 3, rules: 7, apps: 1, sites: 1, mapped_sites: 1, ..Default::default() }
        );
        assert_eq!(export_categories(&new).unwrap(), file);
        // again: nothing more
        let before = dump(&new);
        assert_eq!(import_categories(&new, &file, false).unwrap(), CategoryImport { kept: 2, ..Default::default() });
        assert_eq!(dump(&new), before);
    }

    #[test]
    fn a_trial_changes_nothing() {
        let db = Db::open_in_memory().unwrap();
        app_cat(&db, "Work", &[], &[]);
        app(&db, "Code", 0);
        let before = dump(&db);
        let file = export_categories(&full()).unwrap();
        let trial = import_categories(&db, &file, true).unwrap();
        assert_eq!((trial.categories, trial.apps, trial.sites, trial.mapped_sites), (2, 1, 1, 1));
        assert_eq!(dump(&db), before);
        assert_eq!(import_categories(&db, &file, false).unwrap(), trial);
    }

    #[test]
    fn what_is_here_stays() {
        let db = Db::open_in_memory().unwrap();
        let mine = app_cat(&db, "Mine", &[], &[]);
        let tools = app_cat(&db, "Tools", &["steam*"], &[]);
        let code = app(&db, "Code", mine);
        let f = parse(
            r##"{"Format":"tai-categories","Version":1,"Apps":{"Code":"Work"," ":"Work","new":" "},
                "AppCategories":[{"Name":"Tools","Color":"#000000","Icon":"emoji:1"},{"Name":"Games","Color":"red;x","Icon":"C:\\a.png","Rules":["STEAM*","epic*"]}]}"##,
        );
        let r = import_categories(&db, &f, false).unwrap();
        assert_eq!(r, CategoryImport { categories: 1, rules: 1, skipped_rules: 1, kept: 1, ..Default::default() });
        assert_eq!(db.app_by_id(code).unwrap().unwrap().category_id, mine);
        let cats = db.categories().unwrap();
        // "Work" has only an app that is in another category: not created
        assert_eq!(cats.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Mine", "Tools", "Games"]);
        assert_eq!((cats[1].id, cats[1].color.as_str(), &cats[1].icon_file), (tools, "#3b82f6", &emoji(12)));
        // no colour and icon that can be used
        assert_eq!((cats[2].color.as_str(), &cats[2].icon_file), (COLORS[1], &emoji(1)));
        // the skipped rule is no obstacle later
        let games = Category { color: "#111111".into(), ..cats[2].clone() };
        let rules = db.category_rules(RuleKind::App, games.id).unwrap();
        assert_eq!(rules, ["epic*"]);
        db.save_category(&games, Some(&rules), &[]).unwrap();
        // a category that is only mentioned
        let f = parse(r#"{"Format":"tai-categories","Version":1,"Apps":{"new":"Other"}}"#);
        assert_eq!(import_categories(&db, &f, false).unwrap(), CategoryImport { categories: 1, apps: 1, ..Default::default() });
    }

    #[test]
    fn window_rules_of_a_file() {
        let db = Db::open_in_memory().unwrap();
        let mine = app_cat(&db, "Mine", &[], &[]);
        let word = app(&db, "WINWORD", mine);
        db.save_window_rule(None, word, "*Plan*", mine).unwrap();
        let f = parse(
            r#"{"Format":"tai-categories","Version":1,"TitleRules":[
                {"App":"winword.exe","Title":"*plan*","Category":"Other"},{"App":"WINWORD","Title":"*fun*","Category":"Fun"},
                {"App":"WINWORD","Title":"a.docx","Category":""},{"App":"WINWORD","Title":"*","Category":"Fun"},{"App":" ","Title":"x","Category":"Fun"}]}"#,
        );
        let gen = db.title_gen.load(std::sync::atomic::Ordering::Relaxed);
        // "Other" has only a rule that is here already: not created
        assert_eq!(import_categories(&db, &f, false).unwrap(), CategoryImport { categories: 1, rules: 2, skipped_rules: 1, ..Default::default() });
        assert!(db.title_gen.load(std::sync::atomic::Ordering::Relaxed) > gen);
        let name = |id: i64| db.categories().unwrap().into_iter().find(|c| c.id == id).map(|c| c.name).unwrap_or_default();
        let rules: Vec<_> = db.window_rules().unwrap().into_iter().map(|r| (r.pattern, name(r.category_id))).collect();
        let want = [("*Plan*", "Mine"), ("*fun*", "Fun"), ("a.docx", "")];
        assert_eq!(rules, want.map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(import_categories(&db, &f, false).unwrap(), CategoryImport { skipped_rules: 1, ..Default::default() });
    }

    #[test]
    fn websites_never_seen() {
        let db = Db::open_in_memory().unwrap();
        let fun = app_cat(&db, "Fun", &[], &[]);
        site_cat(&db, "News", "#111111", &["*.example.com"]);
        let main = site(&db, "bilibili.com", 0);
        db.set_app_category_members(&[], &[main], fun).unwrap();
        let f = parse(
            r#"{"Format":"tai-categories","Version":1,
                "Sites":{"www.bilibili.com":"Video","t.example.com":"Video","https://a.com/":"Video"},
                "SitesInAppCategories":{"live.bilibili.com":"Work","m.example.com":"Work"}}"#,
        );
        let r = import_categories(&db, &f, false).unwrap();
        assert_eq!((r.categories, r.sites, r.mapped_sites, r.kept), (2, 2, 2, 0));
        let find = |domain: &str| {
            let id = web::find_site(&db.conn(), domain).unwrap().unwrap();
            db.site_by_id(id).unwrap().unwrap()
        };
        let name = |id: i64| db.web_categories().unwrap().into_iter().find(|c| c.id == id).map(|c| c.name).unwrap_or_default();
        let bili = find("www.bilibili.com");
        assert_eq!((bili.title, bili.duration), (url::site_name("www.bilibili.com"), 0));
        // used now: still sorted
        db.record_web_duration("https://www.bilibili.com/v", "", 60, crate::db::parse_dt("2026-01-05 11:00:00").unwrap()).unwrap();
        assert_eq!((name(find("www.bilibili.com").category_id).as_str(), find("www.bilibili.com").duration), ("Video", 60));
        // the file goes before the rules here, which sort what it says nothing about
        assert_eq!((name(find("t.example.com").category_id), name(find("m.example.com").category_id)), ("Video".into(), "News".into()));
        // what the file does not map follows its main domain, like a website seen for the first time
        let work = db.categories().unwrap().into_iter().find(|c| c.name == "Work").unwrap().id;
        let counted: HashMap<i64, i64> = db.site_app_categories().unwrap().into_iter().collect();
        assert_eq!((counted[&find("www.bilibili.com").id], counted[&find("live.bilibili.com").id]), (fun, work));
        assert!(!counted.contains_key(&find("t.example.com").id));
        assert!(web::find_site(&db.conn(), "https://a.com/").unwrap().is_none());
    }

    #[test]
    fn other_files() {
        let p = |s: &str| CategoryFile::parse(s.as_bytes()).unwrap_err();
        for bad in ["", "[]", "{}", r#"{"Version":1}"#, r#"{"Format":"tai-categories"}"#, r#"{"Format":"x","Version":2}"#, r#"["a.com"]"#] {
            assert_eq!(p(bad), FileError::Bad, "{bad}");
        }
        assert_eq!(p(r#"{"Format":"tai-categories","Version":1,"Apps":[1]}"#), FileError::Bad);
        assert_eq!(p(r#"{"Format":"tai-categories","Version":2,"Apps":[1]}"#), FileError::Newer);
        assert_eq!(CategoryFile::parse(b"\xff\xfe{").unwrap_err(), FileError::Bad);
        assert!(CategoryFile::parse("\u{feff}{\"Format\":\"tai-categories\",\"Version\":1,\"More\":true}".as_bytes()).is_ok());
    }

    #[test]
    fn starter_categories_dry_run_and_apply_preserves_existing() {
        let db = Db::open_in_memory().unwrap();
        let custom = app_cat(&db, "MyWork", &[], &[]);
        db.ensure_app("code", "VS Code", "", r"C:\Apps\Code.exe").unwrap();
        db.ensure_app("msedge", "Edge", "", r"C:\Apps\msedge.exe").unwrap();
        db.ensure_app("customapp", "Custom", "", r"C:\Apps\custom.exe").unwrap();
        let custom_id: i64 = db.conn().query_row("SELECT ID FROM AppModels WHERE Name='customapp'", [], |r| r.get(0)).unwrap();
        db.set_app_category(&[custom_id], custom).unwrap();
        let gh = site(&db, "github.com", 0);
        let bili = site(&db, "bilibili.com", 0);

        // dry_run counts everything without touching the database.
        let preview = apply_starter_categories(&db, true).unwrap();
        assert_eq!(preview.categories, STARTER_APP_CATS.len() + STARTER_SITE_CATS.len());
        assert_eq!((preview.apps, preview.sites, preview.kept), (2, 2, 1));
        assert_eq!(db.categories().unwrap().len(), 1);
        assert_eq!(db.web_categories().unwrap().len(), 0);

        // apply commits and sorts only matching uncategorized items; no phantom apps/sites created.
        let applied = apply_starter_categories(&db, false).unwrap();
        assert_eq!(applied, preview);
        assert_eq!(db.all_apps().unwrap().len(), 3);
        assert_eq!(db.all_sites().unwrap().len(), 2);
        assert_eq!(db.app_by_id(custom_id).unwrap().unwrap().category_id, custom);
        assert!(db.site_by_id(gh).unwrap().unwrap().category_id > 0);
        assert!(db.site_by_id(bili).unwrap().unwrap().category_id > 0);

        // Running again is idempotent.
        let again = apply_starter_categories(&db, false).unwrap();
        assert_eq!((again.categories, again.rules, again.apps, again.sites), (0, 0, 0, 0));
    }

    #[test]
    fn starter_v22_consolidates_legacy_overwrites_and_migrates_once() {
        let db = Db::open_in_memory().unwrap();
        // Legacy v2.1 categories (7 app + 6 site)
        let old_dev = app_cat(&db, "开发", &["code"], &[]);
        let old_chat = app_cat(&db, "沟通", &["weixin"], &[]);
        let old_sys = app_cat(&db, "系统", &["explorer"], &[]);
        let custom = app_cat(&db, "我的自定义", &[], &[]);
        let old_site_video = site_cat(&db, "视频影音", "#e74c3c", &["bilibili.com"]);

        // Apps: one in legacy cat, one matched via Description, one matched via shipping pattern, one custom
        let code_id = app(&db, "code", old_dev);
        let wx_id = app(&db, "weixin", old_chat);
        let sys_id = app(&db, "explorer", old_sys);
        let desc_id = db.ensure_app("weird_proc", "微信开发者工具", r"C:\x\weird_proc.exe", "").unwrap().id;
        let game_id = db.ensure_app("MyGame-Win64-Shipping", "Some Unreal Game", r"D:\Games\MyGame.exe", "").unwrap().id;
        let custom_id = app(&db, "totally_unique_app", custom);

        // Sites: subdomain matching via *.domain.com and legacy site category consolidation
        let sub_gh = site(&db, "gist.github.com", 0);
        let sub_bili = site(&db, "live.bilibili.com", old_site_video);
        let sub_douyin = site(&db, "creator.douyin.com", 0);

        let first = migrate_starter_v22(&db).unwrap().expect("first migration runs");
        assert_eq!(first.categories, 10, "5 app + 5 site categories created");
        assert_eq!(db.meta_get("starter_rev").unwrap().as_deref(), Some("v2.2"));

        // Legacy starter categories are consolidated & removed; custom category stays!
        let app_cat_names: Vec<String> = db.categories().unwrap().into_iter().map(|c| c.name).collect();
        assert_eq!(app_cat_names.len(), 6, "5 starter + 1 custom: {app_cat_names:?}");
        assert!(app_cat_names.contains(&"开发与 AI".to_string()));
        assert!(app_cat_names.contains(&"浏览与沟通".to_string()));
        assert!(app_cat_names.contains(&"系统与工具".to_string()));
        assert!(app_cat_names.contains(&"我的自定义".to_string()));
        assert!(!app_cat_names.contains(&"开发".to_string()));
        assert!(!app_cat_names.contains(&"沟通".to_string()));

        let site_cat_names: Vec<String> = db.web_categories().unwrap().into_iter().map(|c| c.name).collect();
        assert_eq!(site_cat_names.len(), 5, "5 starter site categories: {site_cat_names:?}");
        assert!(!site_cat_names.contains(&"视频影音".to_string()));

        let app_cat_of = |id: i64| -> String {
            let cid = db.app_by_id(id).unwrap().unwrap().category_id;
            db.categories().unwrap().into_iter().find(|c| c.id == cid).map(|c| c.name).unwrap_or_default()
        };
        let site_cat_of = |id: i64| -> String {
            let cid = db.site_by_id(id).unwrap().unwrap().category_id;
            db.web_categories().unwrap().into_iter().find(|c| c.id == cid).map(|c| c.name).unwrap_or_default()
        };
        assert_eq!(app_cat_of(code_id), "开发与 AI");
        assert_eq!(app_cat_of(desc_id), "开发与 AI", "matched by Description");
        assert_eq!(app_cat_of(wx_id), "浏览与沟通");
        assert_eq!(app_cat_of(sys_id), "系统与工具");
        assert_eq!(app_cat_of(game_id), "影音娱乐");
        assert_eq!(app_cat_of(custom_id), "我的自定义", "custom category untouched");
        assert_eq!(site_cat_of(sub_gh), "开发与 AI");
        assert_eq!(site_cat_of(sub_bili), "影音与社交");
        assert_eq!(site_cat_of(sub_douyin), "影音与社交");

        // Second migration call is a no-op; overwrite dry-run reports 0 diffs.
        assert!(migrate_starter_v22(&db).unwrap().is_none());
        let dry = apply_starter_categories_with(&db, true, true).unwrap();
        assert_eq!((dry.categories, dry.rules, dry.apps, dry.sites), (0, 0, 0, 0));
    }
}
