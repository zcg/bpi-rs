use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::cookie::CookieStore;
use reqwest::header::{COOKIE, HeaderValue, ORIGIN, REFERER, USER_AGENT};
use reqwest::{Client, RequestBuilder, Url};
use serde::Deserialize;

#[cfg(feature = "activity")]
use crate::activity::ActivityClient;
#[cfg(feature = "article")]
use crate::article::ArticleClient;
#[cfg(feature = "audio")]
use crate::audio::AudioClient;
#[cfg(feature = "bangumi")]
use crate::bangumi::BangumiClient;
#[cfg(feature = "cheese")]
use crate::cheese::CheeseClient;
#[cfg(feature = "clientinfo")]
use crate::clientinfo::ClientInfoClient;
#[cfg(feature = "comment")]
use crate::comment::CommentClient;
#[cfg(feature = "creativecenter")]
use crate::creativecenter::CreativeCenterClient;
#[cfg(feature = "danmaku")]
use crate::danmaku::DanmakuClient;
#[cfg(feature = "dynamic")]
use crate::dynamic::DynamicClient;
#[cfg(feature = "electric")]
use crate::electric::ElectricClient;
#[cfg(feature = "fav")]
use crate::fav::FavClient;
#[cfg(feature = "historytoview")]
use crate::historytoview::HistoryToViewClient;
#[cfg(feature = "live")]
use crate::live::LiveClient;
#[cfg(feature = "login")]
use crate::login::LoginClient;
#[cfg(feature = "manga")]
use crate::manga::MangaClient;
#[cfg(feature = "message")]
use crate::message::MessageClient;
#[cfg(feature = "misc")]
use crate::misc::MiscClient;
#[cfg(feature = "note")]
use crate::note::NoteClient;
#[cfg(feature = "opus")]
use crate::opus::OpusClient;
#[cfg(feature = "search")]
use crate::search::SearchClient;
use crate::session::Account;
use crate::session::cookie::{format_cookie_pairs, parse_cookie_header as parse_cookie_pairs};
use crate::sign::wbi::WbiKeyCache;
#[cfg(feature = "sponsorblock")]
use crate::sponsorblock::SponsorBlockClient;
#[cfg(feature = "user")]
use crate::user::UserClient;
#[cfg(feature = "video")]
use crate::video::VideoClient;
#[cfg(feature = "video_ranking")]
use crate::video_ranking::VideoRankingClient;
#[cfg(feature = "vip")]
use crate::vip::VipClient;
#[cfg(feature = "wallet")]
use crate::wallet::WalletClient;
#[cfg(feature = "web_widget")]
use crate::web_widget::WebWidgetClient;
use crate::{ApiEnvelope, BpiError};

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
    AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
const DEFAULT_REFERER: &str = "https://www.bilibili.com/";
const DEFAULT_ORIGIN: &str = "https://www.bilibili.com";
const BILIBILI_URL: &str = "https://www.bilibili.com";
const API_BILIBILI_URL: &str = "https://api.bilibili.com";
/// 获取游客 buvid3/buvid4 明文（返回 JSON，不 Set-Cookie，需手动种入 jar）。
const SPI_ENDPOINT: &str = "https://api.bilibili.com/x/frontend/finger/spi";
const AUTH_COOKIE_NAMES: &[&str] = &[
    "DedeUserID",
    "DedeUserID__ckMd5",
    "SESSDATA",
    "bili_jct",
    "buvid3",
];

/// 在构造前配置 [`BpiClient`]。
pub struct BpiClientBuilder {
    timeout: Duration,
    connect_timeout: Duration,
    user_agent: String,
    referer: String,
    origin: String,
    no_proxy: bool,
    proxies: Vec<reqwest::Proxy>,
    cookie: Option<String>,
    account: Option<Account>,
    reqwest_client: Option<Client>,
}

impl fmt::Debug for BpiClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BpiClientBuilder")
            .field("timeout", &self.timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("no_proxy", &self.no_proxy)
            .field("proxy_count", &self.proxies.len())
            .field("has_cookie", &self.cookie.is_some())
            .field("has_account", &self.account.is_some())
            .field("has_custom_reqwest_client", &self.reqwest_client.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for BpiClientBuilder {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            connect_timeout: Duration::from_secs(10),
            user_agent: DEFAULT_USER_AGENT.to_string(),
            referer: DEFAULT_REFERER.to_string(),
            origin: DEFAULT_ORIGIN.to_string(),
            no_proxy: true,
            proxies: Vec::new(),
            cookie: None,
            account: None,
            reqwest_client: None,
        }
    }
}

impl BpiClientBuilder {
    /// 设置请求总超时时间。
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 设置 TCP 连接超时时间。
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// 设置 [`BpiClient::get`] 和 [`BpiClient::post`] 使用的默认 user-agent。
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// 设置 [`BpiClient::get`] 和 [`BpiClient::post`] 使用的默认 referer 请求头。
    pub fn referer(mut self, referer: impl Into<String>) -> Self {
        self.referer = referer.into();
        self
    }

    /// 设置 [`BpiClient::get`] 和 [`BpiClient::post`] 使用的默认 origin 请求头。
    pub fn origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = origin.into();
        self
    }

    /// 控制 reqwest 是否绕过系统代理。
    pub fn no_proxy(mut self, enabled: bool) -> Self {
        self.no_proxy = enabled;
        self
    }

    /// 向 reqwest client builder 添加显式代理。
    pub fn proxy(mut self, proxy: reqwest::Proxy) -> Self {
        self.proxies.push(proxy);
        self
    }

    /// 从原始 Cookie 请求头字符串初始化客户端会话。
    pub fn cookie(mut self, cookie: impl Into<String>) -> Self {
        self.cookie = Some(cookie.into());
        self
    }

    /// 从结构化账号值初始化客户端会话。
    pub fn account(mut self, account: Account) -> Self {
        self.account = Some(account);
        self
    }

    /// 使用外部配置的 reqwest client。
    pub fn reqwest_client(mut self, client: Client) -> Self {
        self.reqwest_client = Some(client);
        self
    }

    /// 构建一个 reqwest client（连接池 / 超时 / 代理 / cookie jar 统一配置）。
    ///
    /// `raw` = 关闭自动内容解码：弹幕 XML 接口需要原始（仍被 deflate 压缩的）
    /// 字节，开了自动解码就只剩文本、无法再走 danmaku 模块的自解压路径。
    /// 其余配置（超时、代理、cookie）与主 client 完全一致。
    ///
    /// 取显式参数而非 `&self`：`build()` 执行到此处时 `self.cookie` 与
    /// `self.account` 已被 move 走，不能再整体借用 `self`。
    fn build_client(
        timeout: Duration,
        connect_timeout: Duration,
        no_proxy: bool,
        proxies: &[reqwest::Proxy],
        jar: &Arc<reqwest::cookie::Jar>,
        raw: bool,
    ) -> Result<Client, BpiError> {
        let mut builder = Client::builder()
            .timeout(timeout)
            .connect_timeout(connect_timeout)
            // 连接池：保留空闲连接供后续请求复用。此前是 `pool_max_idle_per_host(0)`
            // ——即每请求新建 TCP+TLS 握手。B 站 API 集中在少数 host（api /
            // comment / app），握手开销在首页多列并发加载、无限滚动续拉这类
            // 高频请求场景下累积成可感知延迟，弱网下更明显。
            // idle 90s：略短于服务端常见 keep-alive 时限，降低拿到已被对端
            // 单向关闭的半开连接的概率（真复用失败 reqwest 会自动重连兜底）。
            .pool_max_idle_per_host(8)
            .pool_idle_timeout(Duration::from_secs(90))
            .cookie_provider(jar.clone());

        if raw {
            builder = builder.no_gzip().no_brotli().no_deflate();
        } else {
            builder = builder.gzip(true).deflate(true).brotli(true);
        }

        if no_proxy {
            builder = builder.no_proxy();
        }

        for proxy in proxies {
            builder = builder.proxy(proxy.clone());
        }

        Ok(builder.build()?)
    }

    /// 构建客户端，不读取文件、不初始化全局日志，也不使用共享状态。
    pub fn build(self) -> Result<BpiClient, BpiError> {
        let jar = Arc::new(reqwest::cookie::Jar::default());
        let mut account = None;
        let mut cookie_header = None;

        if let Some(cookie) = self.cookie {
            let pairs = parse_cookie_pairs(&cookie)?;
            add_cookie_pairs(&jar, &pairs);
            cookie_header = Some(format_cookie_pairs(&pairs));

            let cookie_account = Account::from_cookie_pairs(&pairs);
            if cookie_account.is_complete() {
                account = Some(cookie_account);
            }
        }

        if let Some(configured_account) = self.account {
            configured_account.validate_complete()?;
            let pairs = configured_account.cookie_pairs();
            add_cookie_pairs(&jar, &pairs);
            cookie_header = Some(format_cookie_pairs(&pairs));
            account = Some(configured_account);
        }

        let client = match &self.reqwest_client {
            Some(client) => client.clone(),
            None => Self::build_client(
                self.timeout,
                self.connect_timeout,
                self.no_proxy,
                &self.proxies,
                &jar,
                false,
            )?,
        };
        // 未解码 client（弹幕 XML 专用）：与主 client 同配置，仅关闭自动解压。
        // 提前构建而非惰性：Client 构造本身很轻（连接池为空，TLS 后端全局
        // 共享），换来 `get_without_response_dedocing` 不再每次调用新建
        // client（此前每拉一次弹幕就重建一次 client + 丢弃整个连接池）。
        let raw_client = Self::build_client(
            self.timeout,
            self.connect_timeout,
            self.no_proxy,
            &self.proxies,
            &jar,
            true,
        )?;

        Ok(BpiClient {
            client,
            raw_client,
            jar,
            account: Mutex::new(account),
            user_agent: validate_header("user_agent", &self.user_agent)?,
            referer: validate_header("referer", &self.referer)?,
            origin: validate_header("origin", &self.origin)?,
            cookie_header: Mutex::new(cookie_header),
            access_token: Mutex::new(None),
            gaia_vtoken: Mutex::new(None),
            wbi_key_cache: WbiKeyCache::default(),
        })
    }
}

/// Bilibili API 客户端。
pub struct BpiClient {
    client: Client,
    /// 关闭自动内容解码的 client（弹幕 XML 等需要原始字节的接口）。
    /// 与主 client 分离是因为内容解码是 client 级配置，无法按请求覆盖；
    /// 共享同一个 cookie jar，登录态一致。
    // danmaku feature 关闭时无人使用（如 --no-default-features 构建），但保留字段
    // 比在构造路径上散落 cfg 更不容易出错：关掉 feature 时省下的只是一个
    // 空连接池 client。
    #[cfg_attr(not(feature = "danmaku"), allow(dead_code))]
    raw_client: Client,
    jar: Arc<reqwest::cookie::Jar>,
    account: Mutex<Option<Account>>,
    user_agent: HeaderValue,
    referer: HeaderValue,
    origin: HeaderValue,
    cookie_header: Mutex<Option<String>>,
    /// APP 端登录令牌（access_key）。PiliPlus 等客户端用它鉴权 APP 写接口
    /// （点赞/投币走 `app.bilibili.com/x/v2/view/*`）；web 扫码登录拿不到它，
    /// 需 TV 扫码/短信登录后保存。
    access_token: Mutex<Option<String>>,
    /// Gaia 风控验证令牌（`grisk_id`）。搜索等接口触发风控后，宿主完成
    /// 极验人机验证，通过 `set_gaia_vtoken` 注入；此后所有 B 站请求自动带
    /// `x-bili-gaia-vtoken` cookie，搜索请求额外带 `gaia_vtoken` 参数。
    gaia_vtoken: Mutex<Option<String>>,
    wbi_key_cache: WbiKeyCache,
}

impl fmt::Debug for BpiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let has_account = self
            .account
            .try_lock()
            .ok()
            .map(|account| account.is_some());
        let has_cookie_header = self
            .cookie_header
            .try_lock()
            .ok()
            .map(|cookie| cookie.is_some());

        f.debug_struct("BpiClient")
            .field("has_account", &has_account)
            .field("has_cookie_header", &has_cookie_header)
            .finish_non_exhaustive()
    }
}

impl BpiClient {
    /// 使用默认配置创建自有客户端。
    pub fn new() -> Result<Self, BpiError> {
        Self::builder().build()
    }

    /// 开始配置客户端。
    pub fn builder() -> BpiClientBuilder {
        BpiClientBuilder::default()
    }

    /// 设置账号信息并更新此客户端的 cookie 状态。
    pub fn set_account(&self, account: Account) -> Result<(), BpiError> {
        account.validate_complete()?;

        let pairs = account.cookie_pairs();
        add_cookie_pairs(&self.jar, &pairs);
        *self
            .cookie_header
            .lock()
            .expect("cookie header mutex poisoned") = Some(format_cookie_pairs(&pairs));
        *self.account.lock().expect("account mutex poisoned") = Some(account);
        tracing::info!("Bilibili account configured");
        Ok(())
    }

    /// 清除此客户端的账号信息。
    pub fn clear_account(&self) {
        *self.account.lock().expect("account mutex poisoned") = None;
        *self
            .cookie_header
            .lock()
            .expect("cookie header mutex poisoned") = None;
        *self
            .access_token
            .lock()
            .expect("access token mutex poisoned") = None;
        expire_auth_cookies(&self.jar);
        tracing::info!("Bilibili account cleared");
    }

    /// 设置 APP 端登录令牌（access_key），供 `app.bilibili.com` 写接口鉴权。
    ///
    /// 来源：TV 扫码登录（`login.tv_qr_poll` 的 `access_token`）或短信登录
    /// （`token_info.access_token`）。`set_account_from_cookie_str` 不包含它。
    pub fn set_access_token(&self, token: impl Into<String>) {
        *self
            .access_token
            .lock()
            .expect("access token mutex poisoned") = Some(token.into());
    }

    /// 读取 APP 端登录令牌（access_key）。
    ///
    /// # Errors
    ///
    /// 未设置时返回错误（web 扫码登录等不含 access_key 的登录态无法调用
    /// APP 写接口；需 TV 扫码/短信重新登录获取）。
    pub fn access_key(&self) -> Result<String, BpiError> {
        self.access_token
            .lock()
            .expect("access token mutex poisoned")
            .clone()
            .ok_or_else(|| BpiError::auth("缺少 access_key，请重新扫码登录"))
    }

    /// 设置 Gaia 风控验证令牌（`grisk_id`）。
    ///
    /// 触发风控后，先用 [`crate::misc::gaia`] 的 `gaia_vgate_register` /
    /// `gaia_vgate_validate` 完成极验验证拿到 `grisk_id`，再注入到这里。
    /// 此后所有 B 站请求自动带 `x-bili-gaia-vtoken` cookie，搜索请求额外带
    /// `gaia_vtoken` 参数，重放原请求即恢复。令牌与设备环境绑定，不随
    /// [`BpiClient::clear_account`] 清除。
    pub fn set_gaia_vtoken(&self, token: impl Into<String>) {
        *self.gaia_vtoken.lock().expect("gaia vtoken mutex poisoned") = Some(token.into());
    }

    /// 清除 Gaia 风控验证令牌。
    pub fn clear_gaia_vtoken(&self) {
        *self.gaia_vtoken.lock().expect("gaia vtoken mutex poisoned") = None;
    }

    pub(crate) fn gaia_vtoken_value(&self) -> Option<String> {
        self.gaia_vtoken
            .lock()
            .expect("gaia vtoken mutex poisoned")
            .clone()
    }

    /// 从原始 Cookie 请求头字符串设置账号信息。
    ///
    /// B站扫码登录响应不含 `buvid3`（游客 cookie，非登录必需）；账号校验只要求
    /// DedeUserID/SESSDATA/bili_jct 三者齐全（见 [`Account::is_complete`]）。
    pub fn set_account_from_cookie_str(&self, cookie_str: &str) -> Result<(), BpiError> {
        let pairs = parse_cookie_pairs(cookie_str)?;
        let account = Account::from_cookie_pairs(&pairs);
        account.validate_complete()?;

        add_cookie_pairs(&self.jar, &pairs);
        *self
            .cookie_header
            .lock()
            .expect("cookie header mutex poisoned") = Some(format_cookie_pairs(&pairs));
        *self.account.lock().expect("account mutex poisoned") = Some(account);
        Ok(())
    }

    /// 检查此客户端是否有登录 cookie。
    pub fn has_login_cookies(&self) -> bool {
        if self
            .cookie_header
            .lock()
            .expect("cookie header mutex poisoned")
            .as_deref()
            .is_some_and(contains_login_cookie)
        {
            return true;
        }

        let url = Url::parse(API_BILIBILI_URL).expect("static Bilibili API URL is valid");
        self.jar
            .cookies(&url)
            .and_then(|cookies| cookies.to_str().ok().map(contains_login_cookie))
            .unwrap_or(false)
    }

    /// 确保 cookie jar 已含游客 buvid3/buvid4。
    ///
    /// B 站风控（-352）要求请求携带 `buvid3`/`buvid4` 标识；无 cookie 的游客客户端
    /// 在 WBI 签名接口（如 `getDanmuInfo`）上会被直接拒绝。这里通过
    /// `/x/frontend/finger/spi` 一次性补齐：spi 只返回明文，不 Set-Cookie，
    /// 需手动种入 jar。已具备时零网络开销直接返回。
    ///
    /// 宿主应在启动后（构建 client、注入持久化 cookie 之后）调用一次——登录
    /// cookie（SESSDATA/bili_jct）本身不含 buvid，写接口（点赞/投币）缺它会
    /// 触发 -352 风控。
    pub async fn ensure_buvid_cookies(&self) -> Result<(), BpiError> {
        if self.has_buvid_cookies() {
            return Ok(());
        }
        let bytes = self.get(SPI_ENDPOINT).send().await?.bytes().await?;
        let resp = ApiEnvelope::<SpiBuvidData>::from_slice(&bytes)?;
        let data = resp
            .data
            .ok_or_else(|| BpiError::parse("获取 buvid 失败"))?;
        add_cookie_pairs(
            &self.jar,
            &[
                ("buvid3".to_string(), data.b_3),
                ("buvid4".to_string(), data.b_4),
            ],
        );
        tracing::info!("游客 buvid3/buvid4 cookie 已补齐");
        Ok(())
    }

    fn has_buvid_cookies(&self) -> bool {
        let url = Url::parse(BILIBILI_URL).expect("static Bilibili URL is valid");
        let Some(cookies) = self.jar.cookies(&url) else {
            return false;
        };
        let pairs = parse_cookie_pairs(cookies.to_str().unwrap_or("")).unwrap_or_default();
        let has = |name: &str| {
            pairs
                .iter()
                .any(|(k, v)| k.as_str() == name && !v.is_empty())
        };
        has("buvid3") && has("buvid4")
    }

    /// 返回当前账号信息。
    pub fn get_account(&self) -> Option<Account> {
        self.account.lock().expect("account mutex poisoned").clone()
    }

    /// 从账号信息获取当前 CSRF token。
    pub fn csrf(&self) -> Result<String, BpiError> {
        let account = self.account.lock().expect("account mutex poisoned");
        let account = account.as_ref().ok_or_else(BpiError::auth_required)?;

        account.csrf().map(str::to_owned)
    }

    /// 使用此客户端默认的 Bilibili 请求头创建 GET 请求。
    pub fn get(&self, url: &str) -> RequestBuilder {
        self.apply_default_headers(url, self.client.get(url))
    }

    /// 创建保留原始压缩响应字节的 GET 请求。
    #[cfg(feature = "danmaku")]
    pub(crate) fn get_without_response_decoding(
        &self,
        url: &str,
    ) -> Result<RequestBuilder, BpiError> {
        // 复用常驻的 raw_client：此前每次调用新建 client，等于每次拉弹幕
        // 都重建一遍连接池并丢弃，握手的 CPU 与延迟全部白付。
        Ok(self.apply_default_headers(url, self.raw_client.get(url)))
    }

    /// 使用此客户端默认的 Bilibili 请求头创建 POST 请求。
    pub fn post(&self, url: &str) -> RequestBuilder {
        self.apply_default_headers(url, self.client.post(url))
    }

    fn apply_default_headers(&self, url: &str, builder: RequestBuilder) -> RequestBuilder {
        let builder = builder
            .header(USER_AGENT, self.user_agent.clone())
            .header(REFERER, self.referer.clone())
            .header(ORIGIN, self.origin.clone());

        if !is_bilibili_url(url) {
            return builder;
        }

        // Gaia 风控令牌以 cookie 形式注入，与登录 cookie 合并下发。
        let gaia_cookie = self
            .gaia_vtoken_value()
            .map(|token| format!("x-bili-gaia-vtoken={token}"));

        let builder = match self
            .cookie_header
            .lock()
            .expect("cookie header mutex poisoned")
            .as_ref()
        {
            Some(cookie_header) => match gaia_cookie {
                Some(gaia_cookie) => {
                    builder.header(COOKIE, format!("{cookie_header}; {gaia_cookie}"))
                }
                None => builder.header(COOKIE, cookie_header),
            },
            None => match gaia_cookie {
                Some(gaia_cookie) => builder.header(COOKIE, gaia_cookie),
                None => builder,
            },
        };

        // B 站风控（-352）检查独立的 `buvid` header（设备指纹明文），仅靠
        // cookie 里的 buvid3 不够——APP 直播接口（`xlive/app-interface/v2/
        // second/getList` 等）缺它直接 -352（PiliPlus 对所有请求全局带
        // `buvid` header，见其 `Request()` 拦截器）。从 jar 读 buvid3 显式
        // 注入；未补齐（buvid3 尚空）时跳过，web 接口不强依赖。
        if let Some(buvid) = self.buvid3_from_jar() {
            builder.header("buvid", buvid)
        } else {
            builder
        }
    }

    /// 从 cookie jar 读取 buvid3 明文。
    ///
    /// 优先 jar（含 [`Self::ensure_buvid_cookies`] 补齐的游客 buvid），其次登录
    /// 账号里的 `buvid3`。返回 None 表示两者都没有——调用方**不要**编造：伪造
    /// buvid 会被弹幕 WS 直接 close 1006 拒掉（见
    /// [`crate::live::message_stream`]），拿一个明显无效的值不如显式报错。
    pub fn buvid3(&self) -> Option<String> {
        self.buvid3_from_jar().or_else(|| {
            self.get_account()
                .map(|a| a.buvid3)
                .filter(|s| !s.is_empty())
        })
    }

    /// 从 cookie jar 读取游客 buvid3 明文（`buvid` header 用）。
    ///
    /// [`Self::ensure_buvid_cookies`] 已保证 jar 含 buvid3；读到（未补齐或
    /// 种在别域）返回 None，调用方跳过 header。
    fn buvid3_from_jar(&self) -> Option<String> {
        self.buvid_from_jar("buvid3")
    }

    /// 从 cookie jar 读取指定名字的 buvid 明文。
    fn buvid_from_jar(&self, name: &str) -> Option<String> {
        let url = Url::parse(BILIBILI_URL).expect("static Bilibili URL is valid");
        let cookies = self.jar.cookies(&url)?;
        let pairs = parse_cookie_pairs(cookies.to_str().ok()?).ok()?;
        pairs
            .into_iter()
            .find_map(|(k, v)| (k == name && !v.is_empty()).then_some(v))
    }

    /// 读取当前 jar 里的 `(buvid3, buvid4)` 明文对，供调用方**持久化设备指纹**。
    ///
    /// 存在的理由：[`Self::ensure_buvid_cookies`] 的快路径
    /// （[`Self::has_buvid_cookies`]）要求 jar 里 **buvid3 与 buvid4 同时**
    /// 非空，而调用方若想把"这台设备"跨进程复用，就需要先把这一对**读出来**
    /// 落盘，下次启动再经 [`BpiClientBuilder::cookie`] 注回去（`build()` 会
    /// 把 builder cookie 种进 jar，见其 `add_cookie_pairs`）。
    ///
    /// 只读 jar、**不做** [`Self::buvid3`] 那种「回退到 account」的兜底：成对
    /// 指纹的语义就是"这两个值是同一次 `spi` 分配下来的"，从 account 单独取
    /// buvid3 再和 jar 里的 buvid4 拼一对会得到**从未存在过的组合**，反而更糟。
    ///
    /// 只有一个非空时返回 `None`（宁可不复用，也不要复用半对）。
    pub fn buvid_pair(&self) -> Option<(String, String)> {
        Some((
            self.buvid_from_jar("buvid3")?,
            self.buvid_from_jar("buvid4")?,
        ))
    }

    /// 把一对已知 buvid 覆盖种进 cookie jar（不发起网络请求）。
    ///
    /// 用途：把 [`Self::clear_account`] 连带过期的设备指纹**原地补回同一对**。
    /// `clear_account` 的 `AUTH_COOKIE_NAMES` 含 `buvid3`，登出后 jar 里的游客
    /// 指纹被清空；若不补，宿主只能重新调 [`Self::ensure_buvid_cookies`]——
    /// 那会向 `spi` 领**全新一对**，等于「每次登出都换一台设备」，与
    /// 「同一台机器」的直觉相反，也会让 B 站侧看到同一用户反复以新设备出现。
    ///
    /// 覆盖语义（`add_cookie_str` 同名同域即替换）保证幂等：重复用同一对调用
    /// 无副作用。
    pub fn set_buvid_cookies(&self, buvid3: &str, buvid4: &str) {
        if buvid3.is_empty() || buvid4.is_empty() {
            return;
        }
        add_cookie_pairs(
            &self.jar,
            &[
                ("buvid3".to_string(), buvid3.to_string()),
                ("buvid4".to_string(), buvid4.to_string()),
            ],
        );
    }

    pub(crate) fn wbi_key_cache(&self) -> &WbiKeyCache {
        &self.wbi_key_cache
    }

    #[cfg(test)]
    fn cookie_header_for_test(&self) -> Option<String> {
        self.cookie_header
            .lock()
            .expect("cookie header mutex poisoned")
            .clone()
    }

    #[cfg(test)]
    fn insert_wbi_keys_for_test(
        &self,
        bucket: impl Into<String>,
        keys: crate::sign::wbi::WbiKeys,
    ) -> Result<(), BpiError> {
        self.wbi_key_cache.insert(bucket, keys)
    }

    #[cfg(test)]
    fn wbi_keys_for_test(
        &self,
        bucket: &str,
    ) -> Result<Option<crate::sign::wbi::WbiKeys>, BpiError> {
        self.wbi_key_cache.get(bucket)
    }
}

impl BpiClient {
    /// 创建 activity 领域客户端。
    #[cfg(feature = "activity")]
    pub fn activity(&self) -> ActivityClient<'_> {
        ActivityClient::new(self)
    }

    /// 创建 article 领域客户端。
    #[cfg(feature = "article")]
    pub fn article(&self) -> ArticleClient<'_> {
        ArticleClient::new(self)
    }

    /// 创建 audio 领域客户端。
    #[cfg(feature = "audio")]
    pub fn audio(&self) -> AudioClient<'_> {
        AudioClient::new(self)
    }

    /// 创建 bangumi 领域客户端。
    #[cfg(feature = "bangumi")]
    pub fn bangumi(&self) -> BangumiClient<'_> {
        BangumiClient::new(self)
    }

    /// 创建 cheese 课程领域客户端。
    #[cfg(feature = "cheese")]
    pub fn cheese(&self) -> CheeseClient<'_> {
        CheeseClient::new(self)
    }

    /// 创建 client info 领域客户端。
    #[cfg(feature = "clientinfo")]
    pub fn clientinfo(&self) -> ClientInfoClient<'_> {
        ClientInfoClient::new(self)
    }

    /// 创建 comment 领域客户端。
    #[cfg(feature = "comment")]
    pub fn comment(&self) -> CommentClient<'_> {
        CommentClient::new(self)
    }

    /// 创建 creative center 领域客户端。
    #[cfg(feature = "creativecenter")]
    pub fn creativecenter(&self) -> CreativeCenterClient<'_> {
        CreativeCenterClient::new(self)
    }

    /// 创建 danmaku 领域客户端。
    #[cfg(feature = "danmaku")]
    pub fn danmaku(&self) -> DanmakuClient<'_> {
        DanmakuClient::new(self)
    }

    /// 创建 dynamic 领域客户端。
    #[cfg(feature = "dynamic")]
    pub fn dynamic(&self) -> DynamicClient<'_> {
        DynamicClient::new(self)
    }

    /// 创建 electric charging 领域客户端。
    #[cfg(feature = "electric")]
    pub fn electric(&self) -> ElectricClient<'_> {
        ElectricClient::new(self)
    }

    /// 创建 favorite 领域客户端。
    #[cfg(feature = "fav")]
    pub fn fav(&self) -> FavClient<'_> {
        FavClient::new(self)
    }

    /// 创建 history and to-view 领域客户端。
    #[cfg(feature = "historytoview")]
    pub fn historytoview(&self) -> HistoryToViewClient<'_> {
        HistoryToViewClient::new(self)
    }

    /// 创建 login 领域客户端。
    #[cfg(feature = "login")]
    pub fn login(&self) -> LoginClient<'_> {
        LoginClient::new(self)
    }

    /// 创建 live 领域客户端。
    #[cfg(feature = "live")]
    pub fn live(&self) -> LiveClient<'_> {
        LiveClient::new(self)
    }

    /// 创建 manga 领域客户端。
    #[cfg(feature = "manga")]
    pub fn manga(&self) -> MangaClient<'_> {
        MangaClient::new(self)
    }

    /// 创建 misc 领域客户端。
    #[cfg(feature = "misc")]
    pub fn misc(&self) -> MiscClient<'_> {
        MiscClient::new(self)
    }

    /// 创建 message 领域客户端。
    #[cfg(feature = "message")]
    pub fn message(&self) -> MessageClient<'_> {
        MessageClient::new(self)
    }

    /// 创建 note 领域客户端。
    #[cfg(feature = "note")]
    pub fn note(&self) -> NoteClient<'_> {
        NoteClient::new(self)
    }

    /// 创建 opus 领域客户端。
    #[cfg(feature = "opus")]
    pub fn opus(&self) -> OpusClient<'_> {
        OpusClient::new(self)
    }

    /// 创建 search 领域客户端。
    #[cfg(feature = "search")]
    pub fn search(&self) -> SearchClient<'_> {
        SearchClient::new(self)
    }

    /// 创建 SponsorBlock 第三方客户端。
    ///
    /// 与其它领域客户端不同，它不使用 B 站请求头与 cookie，可通过
    /// [`SponsorBlockClient::with_server`] 换服务端。
    #[cfg(feature = "sponsorblock")]
    pub fn sponsor_block(&self) -> SponsorBlockClient<'_> {
        SponsorBlockClient::new(self)
    }

    /// 创建 video 领域客户端。
    #[cfg(feature = "video")]
    pub fn video(&self) -> VideoClient<'_> {
        VideoClient::new(self)
    }

    /// 创建 video ranking 领域客户端。
    #[cfg(feature = "video_ranking")]
    pub fn video_ranking(&self) -> VideoRankingClient<'_> {
        VideoRankingClient::new(self)
    }

    /// 创建 VIP 领域客户端。
    #[cfg(feature = "vip")]
    pub fn vip(&self) -> VipClient<'_> {
        VipClient::new(self)
    }

    /// 创建 wallet 领域客户端。
    #[cfg(feature = "wallet")]
    pub fn wallet(&self) -> WalletClient<'_> {
        WalletClient::new(self)
    }

    /// 创建 user 领域客户端。
    #[cfg(feature = "user")]
    pub fn user(&self) -> UserClient<'_> {
        UserClient::new(self)
    }

    /// 创建 web widget 领域客户端。
    #[cfg(feature = "web_widget")]
    pub fn web_widget(&self) -> WebWidgetClient<'_> {
        WebWidgetClient::new(self)
    }

    /// 从结构化账号配置创建客户端。
    pub fn from_config(config: &Account) -> Result<Self, BpiError> {
        Self::builder().account(config.clone()).build()
    }
}

#[derive(Deserialize)]
struct SpiBuvidData {
    b_3: String,
    b_4: String,
}

fn add_cookie_pairs(jar: &reqwest::cookie::Jar, pairs: &[(String, String)]) {
    let url = Url::parse(BILIBILI_URL).expect("static Bilibili URL is valid");
    for (key, value) in pairs {
        let cookie = format!("{key}={value}; Domain=.bilibili.com; Path=/");
        jar.add_cookie_str(&cookie, &url);
    }
}

fn expire_auth_cookies(jar: &reqwest::cookie::Jar) {
    let url = Url::parse(BILIBILI_URL).expect("static Bilibili URL is valid");
    for key in AUTH_COOKIE_NAMES {
        let cookie = format!(
            "{key}=; Max-Age=0; Expires=Thu, 01 Jan 1970 00:00:00 GMT; Domain=.bilibili.com; Path=/"
        );
        jar.add_cookie_str(&cookie, &url);
    }
}

fn contains_login_cookie(cookie_header: &str) -> bool {
    parse_cookie_pairs(cookie_header)
        .map(|pairs| {
            pairs
                .iter()
                .any(|(key, value)| key.eq_ignore_ascii_case("SESSDATA") && !value.is_empty())
        })
        .unwrap_or(false)
}

fn validate_header(field: &'static str, value: &str) -> Result<HeaderValue, BpiError> {
    HeaderValue::from_str(value)
        .map_err(|_| BpiError::invalid_parameter(field, "invalid header value"))
}

fn is_bilibili_url(url: &str) -> bool {
    Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(|host| host.ends_with("bilibili.com")))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_creates_owned_client_without_account_side_effects() -> Result<(), BpiError> {
        let client = BpiClient::builder().build()?;

        assert!(client.get_account().is_none());
        Ok(())
    }

    #[test]
    fn builder_keeps_cookie_state_isolated_between_clients() -> Result<(), BpiError> {
        let first = BpiClient::builder().cookie("SESSDATA=first").build()?;
        let second = BpiClient::builder().cookie("SESSDATA=second").build()?;

        assert_ne!(
            first.cookie_header_for_test(),
            second.cookie_header_for_test()
        );
        Ok(())
    }

    #[test]
    fn client_debug_does_not_expose_cookie_credentials() -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .cookie(
                "DedeUserID=42; SESSDATA=secret-session; bili_jct=secret-csrf; buvid3=secret-buvid",
            )
            .build()?;

        let debug = format!("{client:?}");

        assert!(debug.contains("BpiClient"));
        assert!(debug.contains("has_account: Some(true)"));
        assert!(debug.contains("has_cookie_header: Some(true)"));
        assert!(!debug.contains("secret-session"));
        assert!(!debug.contains("secret-csrf"));
        assert!(!debug.contains("secret-buvid"));
        Ok(())
    }

    #[test]
    fn builder_debug_does_not_expose_cookie_credentials() {
        let builder = BpiClient::builder()
            .cookie(
                "DedeUserID=42; SESSDATA=secret-session; bili_jct=secret-csrf; buvid3=secret-buvid",
            )
            .account(Account::new(
                "42".to_string(),
                "account-session".to_string(),
                "account-csrf".to_string(),
                "account-buvid".to_string(),
            ));

        let debug = format!("{builder:?}");

        assert!(debug.contains("BpiClientBuilder"));
        assert!(debug.contains("has_cookie: true"));
        assert!(debug.contains("has_account: true"));
        assert!(!debug.contains("secret-session"));
        assert!(!debug.contains("secret-csrf"));
        assert!(!debug.contains("secret-buvid"));
        assert!(!debug.contains("account-session"));
        assert!(!debug.contains("account-csrf"));
        assert!(!debug.contains("account-buvid"));
    }

    #[test]
    fn clear_account_removes_login_cookie_state() -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .cookie("DedeUserID=42; SESSDATA=session; bili_jct=csrf; buvid3=buvid")
            .build()?;
        assert!(client.has_login_cookies());

        client.clear_account();

        assert!(!client.has_login_cookies());
        assert!(client.cookie_header_for_test().is_none());
        assert!(client.get_account().is_none());
        Ok(())
    }

    #[test]
    fn has_login_cookies_requires_sessdata_cookie() -> Result<(), BpiError> {
        let client = BpiClient::builder().cookie("buvid3=buvid").build()?;

        assert!(!client.has_login_cookies());
        Ok(())
    }

    #[test]
    fn has_buvid_cookies_requires_both_guest_cookies() -> Result<(), BpiError> {
        let empty = BpiClient::builder().build()?;
        assert!(!empty.has_buvid_cookies());

        let only_b3 = BpiClient::builder().cookie("buvid3=buvid").build()?;
        assert!(!only_b3.has_buvid_cookies());

        let both = BpiClient::builder()
            .cookie("buvid3=buvid; buvid4=buvid4")
            .build()?;
        assert!(both.has_buvid_cookies());
        Ok(())
    }

    #[test]
    fn cookie_string_preserves_dede_user_id_ckmd5_cookie() -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .cookie(
                "DedeUserID=42; DedeUserID__ckMd5=ck; SESSDATA=session; bili_jct=csrf; buvid3=buvid",
            )
            .build()?;

        let cookie_header = client
            .cookie_header_for_test()
            .ok_or_else(|| BpiError::unsupported_response("missing cookie header"))?;

        assert!(cookie_header.contains("DedeUserID__ckMd5=ck"));
        Ok(())
    }

    #[test]
    fn builder_rejects_cookie_strings_without_pairs() {
        let result = BpiClient::builder().cookie("not-a-cookie").build();

        assert!(matches!(
            result,
            Err(BpiError::InvalidParameter {
                field: "cookie",
                ..
            })
        ));
    }

    #[test]
    fn builder_rejects_incomplete_structured_account() {
        let result = BpiClient::builder().account(Account::default()).build();

        assert!(matches!(
            result,
            Err(BpiError::InvalidParameter {
                field: "account",
                ..
            })
        ));
    }

    #[test]
    fn set_account_rejects_incomplete_account_without_replacing_existing_state()
    -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .cookie("DedeUserID=42; SESSDATA=session; bili_jct=csrf; buvid3=buvid")
            .build()?;

        let err = client.set_account(Account::default()).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "account",
                ..
            }
        ));
        assert_eq!(client.csrf()?, "csrf");
        assert!(client.has_login_cookies());
        Ok(())
    }

    #[test]
    fn set_account_from_cookie_str_rejects_incomplete_login_cookie_without_replacing_existing_state()
    -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .cookie("DedeUserID=42; SESSDATA=session; bili_jct=csrf; buvid3=buvid")
            .build()?;

        let err = client
            .set_account_from_cookie_str("buvid3=guest-buvid")
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "account",
                ..
            }
        ));
        assert_eq!(client.csrf()?, "csrf");
        assert!(client.has_login_cookies());
        Ok(())
    }

    #[test]
    fn builder_applies_default_headers_to_requests() -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .user_agent("test-agent")
            .referer("https://example.com/referer")
            .origin("https://example.com")
            .build()?;

        let request = client.get("https://api.bilibili.com/x/test").build()?;

        assert_eq!(request.headers()[USER_AGENT], "test-agent");
        assert_eq!(request.headers()[REFERER], "https://example.com/referer");
        assert_eq!(request.headers()[ORIGIN], "https://example.com");
        Ok(())
    }

    #[cfg(feature = "danmaku")]
    #[test]
    fn raw_response_request_keeps_default_headers_and_cookie() -> Result<(), BpiError> {
        let client = BpiClient::builder()
            .user_agent("test-agent")
            .cookie("DedeUserID=42; SESSDATA=session; bili_jct=csrf; buvid3=buvid")
            .build()?;

        let request = client
            .get_without_response_decoding("https://api.bilibili.com/x/v2/dm/history")?
            .build()?;

        assert_eq!(request.headers()[USER_AGENT], "test-agent");
        assert!(
            request
                .headers()
                .get(COOKIE)
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value.contains("SESSDATA=session"))
        );
        Ok(())
    }

    #[test]
    fn builder_accepts_explicit_proxy_configuration() -> Result<(), BpiError> {
        let proxy = reqwest::Proxy::http("http://127.0.0.1:8080")?;

        let client = BpiClient::builder().no_proxy(false).proxy(proxy).build()?;

        assert!(client.get_account().is_none());
        Ok(())
    }

    #[test]
    fn builder_keeps_wbi_key_cache_isolated_between_clients() -> Result<(), BpiError> {
        let first = BpiClient::new()?;
        let second = BpiClient::new()?;

        first.insert_wbi_keys_for_test(
            "2026-07-02T10",
            crate::sign::wbi::WbiKeys::new("abcdefghijklmnopqrstuvwxyz123456", "sub-key-a")?,
        )?;
        second.insert_wbi_keys_for_test(
            "2026-07-02T10",
            crate::sign::wbi::WbiKeys::new("ABCDEFGHIJKLMNOPQRSTUVWXYZ654321", "sub-key-b")?,
        )?;

        assert_ne!(
            first.wbi_keys_for_test("2026-07-02T10")?,
            second.wbi_keys_for_test("2026-07-02T10")?
        );
        Ok(())
    }

    #[cfg(feature = "web_widget")]
    #[test]
    fn web_widget_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _web_widget = client.web_widget();

        Ok(())
    }

    #[cfg(feature = "activity")]
    #[test]
    fn activity_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _activity = client.activity();

        Ok(())
    }

    #[cfg(feature = "audio")]
    #[test]
    fn audio_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _audio = client.audio();

        Ok(())
    }

    #[cfg(feature = "article")]
    #[test]
    fn article_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _article = client.article();

        Ok(())
    }

    #[cfg(feature = "bangumi")]
    #[test]
    fn bangumi_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _bangumi = client.bangumi();

        Ok(())
    }

    #[cfg(feature = "cheese")]
    #[test]
    fn cheese_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _cheese = client.cheese();

        Ok(())
    }

    #[cfg(feature = "wallet")]
    #[test]
    fn wallet_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _wallet = client.wallet();

        Ok(())
    }

    #[cfg(feature = "opus")]
    #[test]
    fn opus_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _opus = client.opus();

        Ok(())
    }

    #[cfg(feature = "misc")]
    #[test]
    fn misc_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _misc = client.misc();

        Ok(())
    }

    #[cfg(feature = "message")]
    #[test]
    fn message_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _message = client.message();

        Ok(())
    }

    #[cfg(feature = "vip")]
    #[test]
    fn vip_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _vip = client.vip();

        Ok(())
    }

    #[cfg(feature = "comment")]
    #[test]
    fn comment_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _comment = client.comment();

        Ok(())
    }

    #[cfg(feature = "creativecenter")]
    #[test]
    fn creativecenter_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _creativecenter = client.creativecenter();

        Ok(())
    }

    #[cfg(feature = "electric")]
    #[test]
    fn electric_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _electric = client.electric();

        Ok(())
    }

    #[cfg(feature = "fav")]
    #[test]
    fn fav_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _fav = client.fav();

        Ok(())
    }

    #[cfg(feature = "historytoview")]
    #[test]
    fn historytoview_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _historytoview = client.historytoview();

        Ok(())
    }

    #[cfg(feature = "manga")]
    #[test]
    fn manga_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _manga = client.manga();

        Ok(())
    }

    #[cfg(feature = "note")]
    #[test]
    fn note_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _note = client.note();

        Ok(())
    }

    #[cfg(feature = "dynamic")]
    #[test]
    fn dynamic_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _dynamic = client.dynamic();

        Ok(())
    }

    #[cfg(feature = "danmaku")]
    #[test]
    fn danmaku_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _danmaku = client.danmaku();

        Ok(())
    }

    #[cfg(feature = "search")]
    #[test]
    fn search_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _search = client.search();

        Ok(())
    }

    #[cfg(feature = "user")]
    #[test]
    fn user_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _user = client.user();

        Ok(())
    }

    #[cfg(feature = "video_ranking")]
    #[test]
    fn video_ranking_domain_client_can_be_created() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        let _video_ranking = client.video_ranking();

        Ok(())
    }

    #[cfg(all(feature = "article", feature = "video", feature = "fav"))]
    #[test]
    fn module_clients_expose_write_capability_futures() -> Result<(), BpiError> {
        let client = BpiClient::new()?;

        std::mem::drop(
            client
                .article()
                .like(crate::article::ArticleLikeParams::new(1, true)?),
        );
        std::mem::drop(
            client
                .video()
                .like(crate::video::VideoLikeParams::from_aid(1, 1)?),
        );
        std::mem::drop(
            client
                .fav()
                .add_folder(crate::fav::FavFolderAddParams::new("title")?.privacy(1)?),
        );

        Ok(())
    }
}
