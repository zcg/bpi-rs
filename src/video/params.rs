use crate::ids::{Aid, Bvid, Cid};
use crate::{BpiError, BpiResult};

/// 用 AV 数字 ID 或 BV 字符串 ID 标识一个 Bilibili 视频。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoId {
    /// AV 数字视频 ID。
    Aid(Aid),
    /// BV 字符串视频 ID。
    Bvid(Bvid),
}

/// `/x/web-interface/view` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoViewParams {
    id: VideoId,
}

impl VideoViewParams {
    /// 使用已验证的 AV ID 创建视频详情参数。
    pub fn from_aid(aid: Aid) -> Self {
        Self {
            id: VideoId::Aid(aid),
        }
    }

    /// 使用已验证的 BV ID 创建视频详情参数。
    pub fn from_bvid(bvid: Bvid) -> Self {
        Self {
            id: VideoId::Bvid(bvid),
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        video_id_query_pairs(&self.id)
    }
}

/// `/x/web-interface/view/detail` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoDetailParams {
    id: VideoId,
    need_elec: Option<u8>,
}

impl VideoDetailParams {
    /// 使用已验证的 AV ID 创建详情参数。
    pub fn from_aid(aid: Aid) -> Self {
        Self::new(VideoId::Aid(aid))
    }

    /// 使用已验证的 BV ID 创建详情参数。
    pub fn from_bvid(bvid: Bvid) -> Self {
        Self::new(VideoId::Bvid(bvid))
    }

    fn new(id: VideoId) -> Self {
        Self {
            id,
            need_elec: None,
        }
    }

    /// 控制详情接口是否包含充电数据。
    pub fn need_elec(mut self, need_elec: bool) -> Self {
        self.need_elec = Some(u8::from(need_elec));
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = video_id_query_pairs(&self.id);

        if let Some(need_elec) = self.need_elec {
            params.push(("need_elec", need_elec.to_string()));
        }

        params
    }
}

/// `/x/player/pagelist` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoPageListParams {
    id: VideoId,
}

impl VideoPageListParams {
    /// 使用已验证的 AV ID 创建分 P 列表参数。
    pub fn from_aid(aid: Aid) -> Self {
        Self {
            id: VideoId::Aid(aid),
        }
    }

    /// 使用已验证的 BV ID 创建分 P 列表参数。
    pub fn from_bvid(bvid: Bvid) -> Self {
        Self {
            id: VideoId::Bvid(bvid),
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        video_id_query_pairs(&self.id)
    }
}

/// `/x/web-interface/archive/desc` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoDescParams {
    id: VideoId,
}

impl VideoDescParams {
    /// 使用已验证的 AV ID 创建简介参数。
    pub fn from_aid(aid: Aid) -> Self {
        Self {
            id: VideoId::Aid(aid),
        }
    }

    /// 使用已验证的 BV ID 创建简介参数。
    pub fn from_bvid(bvid: Bvid) -> Self {
        Self {
            id: VideoId::Bvid(bvid),
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        video_id_query_pairs(&self.id)
    }
}

/// `/x/player/wbi/playurl` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoPlayUrlParams {
    id: VideoId,
    cid: Cid,
    qn: Option<u64>,
    fnval: Option<u64>,
    fnver: Option<u64>,
    fourk: Option<u8>,
    platform: String,
    high_quality: Option<u8>,
    try_look: Option<u8>,
    dm_img: bool,
    /// `gaia_source`（PiliPlus 取 `'pre-load'`）。
    gaia_source: Option<String>,
    /// `isGaiaAvoided`（PiliPlus 取 `true`）。
    ///
    /// 字面意思是「本次请求已经走过 gaia 风控，请勿重复执行」。**不带它时**，
    /// 服务端会把匿名请求重新丢进风控，而风控对匿名的处置通常是**降档**。
    is_gaia_avoided: Option<u8>,
    /// `web_location`（PiliPlus 取 `1315873`）。网页端播放器入口标识。
    web_location: Option<u32>,
    /// `voice_balance`（PiliPlus 取 `0`）。
    voice_balance: Option<u8>,
}

impl VideoPlayUrlParams {
    /// 使用已验证的 AV ID 和分 P/内容 ID 创建播放 URL 参数。
    pub fn from_aid(aid: Aid, cid: Cid) -> Self {
        Self::new(VideoId::Aid(aid), cid)
    }

    /// 使用已验证的 BV ID 和分 P/内容 ID 创建播放 URL 参数。
    pub fn from_bvid(bvid: Bvid, cid: Cid) -> Self {
        Self::new(VideoId::Bvid(bvid), cid)
    }

    fn new(id: VideoId, cid: Cid) -> Self {
        Self {
            id,
            cid,
            qn: None,
            fnval: None,
            fnver: None,
            fourk: None,
            platform: "pc".to_string(),
            high_quality: None,
            try_look: None,
            dm_img: false,
            gaia_source: None,
            is_gaia_avoided: None,
            web_location: None,
            voice_balance: None,
        }
    }

    /// 设置 `voice_balance`（PiliPlus 取 `0`）。
    pub fn voice_balance(mut self, on: bool) -> Self {
        self.voice_balance = Some(u8::from(on));
        self
    }

    /// 设置 `gaia_source`（PiliPlus 用 `'pre-load'`）。
    pub fn gaia_source(mut self, source: impl Into<String>) -> Self {
        self.gaia_source = Some(source.into());
        self
    }

    /// 设置 `isGaiaAvoided`（PiliPlus 用 `true`）。
    ///
    /// ⚠️ 这是**绕过服务端风控检查**的声明式参数。只在"确实已经处理过风控"的
    /// 路径上用它 —— 也就是 [`crate::risk_control`] 已经跑过、或者本次是匿名
    /// 的 `try_look` 提档请求。**不要**在普通登录请求上无脑带上：那样等于
    /// 声明"这次没过风控"，而实际没过。
    pub fn is_gaia_avoided(mut self, avoided: bool) -> Self {
        self.is_gaia_avoided = Some(u8::from(avoided));
        self
    }

    /// 设置 `web_location`（PiliPlus 用 `1315873`）。
    pub fn web_location(mut self, location: u32) -> Self {
        self.web_location = Some(location);
        self
    }

    /// 设置请求的清晰度代码。
    pub fn quality(mut self, qn: u64) -> Self {
        self.qn = Some(qn);
        self
    }

    /// 设置 Bilibili 流格式位掩码。
    pub fn format_flags(mut self, fnval: u64) -> Self {
        self.fnval = Some(fnval);
        self
    }

    /// 设置流格式版本。
    pub fn format_version(mut self, fnver: u64) -> Self {
        self.fnver = Some(fnver);
        self
    }

    /// 控制是否允许 4K 流。
    pub fn fourk(mut self, enabled: bool) -> Self {
        self.fourk = Some(u8::from(enabled));
        self
    }

    /// 设置 API 平台标记。默认值为 `pc`。
    pub fn platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = platform.into();
        self
    }

    /// 设置高画质播放标记。
    pub fn high_quality(mut self, enabled: bool) -> Self {
        self.high_quality = Some(u8::from(enabled));
        self
    }

    /// 控制是否请求试看。
    pub fn try_look(mut self, enabled: bool) -> Self {
        self.try_look = Some(u8::from(enabled));
        self
    }

    /// 附带四个 `dm_img_*` 风控辅助参数（`dm_img_list` / `dm_img_str` /
    /// `dm_cover_img_str` / `dm_img_inter`），取值由
    /// [`crate::misc::try_look_dm_img_pairs`] 生成（**长随机 base64**，
    /// 形状像真实指纹；不是 WBI 用的那个 2 字符短采样）。
    ///
    /// **它与 [`Self::try_look`] 是"两要素同时成立"才生效的组合**，不是各自独立的
    /// 开关。匿名请求 `/x/player/wbi/playurl` 时，实测的必要性矩阵（同一视频、
    /// 每格重复 2 轮结果一致）为：
    ///
    /// | 发的参数 | 匿名拿到的 `dash.video[].id` |
    /// |---|---|
    /// | 都不加 | `[16,32]`（360P/480P） |
    /// | **只加** `try_look=1` | `[16,32]` — 无效 |
    /// | **只加** 四个 `dm_img_*` | `[16,32]` — 无效 |
    /// | `try_look=1` **+** 四个 `dm_img_*` | `[16,32,64,80]` — 720P + 1080P 解锁 |
    ///
    /// 且**四个一个都不能少**（单独抽掉 `dm_img_inter` 就退回 `[16,32]`）。
    /// 只发 `try_look` 的做法之所以在别处"看起来有效"，是因为那些实现在 2026-05
    /// 之后补上了 `dm_img_*`；抄旧版参数会复现"免登录 1080P 看不了"。
    ///
    /// 本方法只负责**把参数带上**；要不要发由调用方按登录态决定（已登录时 B 站按
    /// 账号等级给流，多发无意义且可能干扰）。
    ///
    /// 这是一套启发式校验，B 站随时可能改判据（历史上已失效过两次）。因此它必须
    /// 能**静默失败**：最坏情况就是退回 360P/480P，不会让播放本身出错。
    pub fn dm_img(mut self, enabled: bool) -> Self {
        self.dm_img = enabled;
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("cid", self.cid.to_string())];

        match &self.id {
            VideoId::Aid(aid) => params.push(("avid", aid.to_string())),
            VideoId::Bvid(bvid) => params.push(("bvid", bvid.to_string())),
        }
        if let Some(qn) = self.qn {
            params.push(("qn", qn.to_string()));
        }
        if let Some(fnval) = self.fnval {
            params.push(("fnval", fnval.to_string()));
        }
        if let Some(fnver) = self.fnver {
            params.push(("fnver", fnver.to_string()));
        }
        if let Some(fourk) = self.fourk {
            params.push(("fourk", fourk.to_string()));
        }
        params.push(("platform", self.platform.clone()));
        if let Some(high_quality) = self.high_quality {
            params.push(("high_quality", high_quality.to_string()));
        }
        if let Some(try_look) = self.try_look {
            params.push(("try_look", try_look.to_string()));
        }
        if self.dm_img {
            // 四个必须**成组**出现，单独抽掉任何一个就整体失效（见 `dm_img`）。
            // 它们在这里进入 `query_pairs`，因而会一并参与 WBI 签名——
            // 这与调用方手写塞进 query 的做法不同，但正是 WBI 的既定形态。
            //
            // ⚠️ 用的是 `try_look_dm_img_pairs()`（**长随机 base64**）而**不是**
            // `dm_img_query_pairs()`（2 字符短采样）：后者是给 WBI 签名用的短
            // 确定性值，撑不起提档 —— B 站校验 `try_look` 时看的是这四个参数
            // 「形状像不像指纹」，2 个字符明显不是。2026-10-06 实机验证过：用
            // 2 字符版本时匿名仍然只有 360P/480P。两个函数的区别见
            // `crate::misc::fingerprint::try_look_dm_img_pairs` 的文档。
            params.extend(crate::misc::try_look_dm_img_pairs());
        }
        if let Some(src) = &self.gaia_source {
            params.push(("gaia_source", src.clone()));
        }
        if let Some(avoided) = self.is_gaia_avoided {
            params.push(("isGaiaAvoided", avoided.to_string()));
        }
        if let Some(loc) = self.web_location {
            params.push(("web_location", loc.to_string()));
        }
        if let Some(vb) = self.voice_balance {
            params.push(("voice_balance", vb.to_string()));
        }

        params
    }
}

/// `/x/player/online/total` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoOnlineTotalParams {
    id: VideoId,
    cid: Cid,
}

impl VideoOnlineTotalParams {
    pub fn from_aid(aid: Aid, cid: Cid) -> Self {
        Self {
            id: VideoId::Aid(aid),
            cid,
        }
    }

    pub fn from_bvid(bvid: Bvid, cid: Cid) -> Self {
        Self {
            id: VideoId::Bvid(bvid),
            cid,
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("cid", self.cid.to_string())];
        params.extend(video_id_query_pairs(&self.id));
        params
    }
}

/// `/x/player/wbi/v2` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoPlayerInfoParams {
    id: VideoId,
    cid: Cid,
    season_id: Option<u64>,
    ep_id: Option<u64>,
}

impl VideoPlayerInfoParams {
    pub fn from_aid(aid: Aid, cid: Cid) -> Self {
        Self::new(VideoId::Aid(aid), cid)
    }

    pub fn from_bvid(bvid: Bvid, cid: Cid) -> Self {
        Self::new(VideoId::Bvid(bvid), cid)
    }

    fn new(id: VideoId, cid: Cid) -> Self {
        Self {
            id,
            cid,
            season_id: None,
            ep_id: None,
        }
    }

    pub fn season_id(mut self, season_id: u64) -> BpiResult<Self> {
        self.season_id = Some(validate_nonzero_u64("season_id", season_id)?);
        Ok(self)
    }

    pub fn ep_id(mut self, ep_id: u64) -> BpiResult<Self> {
        self.ep_id = Some(validate_nonzero_u64("ep_id", ep_id)?);
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("cid", self.cid.to_string())];
        params.extend(video_id_query_pairs(&self.id));
        if let Some(season_id) = self.season_id {
            params.push(("season_id", season_id.to_string()));
        }
        if let Some(ep_id) = self.ep_id {
            params.push(("ep_id", ep_id.to_string()));
        }
        params
    }
}

/// `/x/web-interface/archive/related` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoRelatedParams {
    id: VideoId,
}

impl VideoRelatedParams {
    pub fn from_aid(aid: Aid) -> Self {
        Self {
            id: VideoId::Aid(aid),
        }
    }

    pub fn from_bvid(bvid: Bvid) -> Self {
        Self {
            id: VideoId::Bvid(bvid),
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        video_id_query_pairs(&self.id)
    }
}

/// `/x/web-interface/wbi/index/top/feed/rcmd` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoHomepageRecommendationsParams {
    page_size: u8,
    fresh_idx: u32,
    fetch_row: u32,
}

impl VideoHomepageRecommendationsParams {
    pub fn new() -> Self {
        Self {
            page_size: 12,
            fresh_idx: 1,
            fetch_row: 1,
        }
    }

    pub fn page_size(mut self, page_size: u8) -> BpiResult<Self> {
        if page_size == 0 || page_size > 30 {
            return Err(BpiError::invalid_parameter(
                "ps",
                "value must be between 1 and 30",
            ));
        }

        self.page_size = page_size;
        Ok(self)
    }

    pub fn fresh_idx(mut self, fresh_idx: u32) -> BpiResult<Self> {
        self.fresh_idx = validate_nonzero_u32("fresh_idx", fresh_idx)?;
        Ok(self)
    }

    pub fn fetch_row(mut self, fetch_row: u32) -> BpiResult<Self> {
        self.fetch_row = validate_nonzero_u32("fetch_row", fetch_row)?;
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("fresh_type", "4".to_string()),
            ("ps", self.page_size.to_string()),
            ("fresh_idx", self.fresh_idx.to_string()),
            ("fresh_idx_1h", self.fresh_idx.to_string()),
            ("brush", self.fresh_idx.to_string()),
            ("fetch_row", self.fetch_row.to_string()),
        ]
    }
}

impl Default for VideoHomepageRecommendationsParams {
    fn default() -> Self {
        Self::new()
    }
}

/// `/x/web-interface/view/conclusion/get` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoAiSummaryParams {
    id: VideoId,
    cid: Cid,
    up_mid: u64,
}

impl VideoAiSummaryParams {
    pub fn from_aid(aid: Aid, cid: Cid, up_mid: u64) -> BpiResult<Self> {
        Self::new(VideoId::Aid(aid), cid, up_mid)
    }

    pub fn from_bvid(bvid: Bvid, cid: Cid, up_mid: u64) -> BpiResult<Self> {
        Self::new(VideoId::Bvid(bvid), cid, up_mid)
    }

    fn new(id: VideoId, cid: Cid, up_mid: u64) -> BpiResult<Self> {
        Ok(Self {
            id,
            cid,
            up_mid: validate_nonzero_u64("up_mid", up_mid)?,
        })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![
            ("cid", self.cid.to_string()),
            ("up_mid", self.up_mid.to_string()),
        ];
        params.extend(video_id_query_pairs(&self.id));
        params
    }
}

/// `/x/web-interface/view/detail/tag` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoTagsParams {
    id: VideoId,
    cid: Option<Cid>,
}

impl VideoTagsParams {
    pub fn from_aid(aid: Aid) -> Self {
        Self {
            id: VideoId::Aid(aid),
            cid: None,
        }
    }

    pub fn from_bvid(bvid: Bvid) -> Self {
        Self {
            id: VideoId::Bvid(bvid),
            cid: None,
        }
    }

    pub fn cid(mut self, cid: Cid) -> Self {
        self.cid = Some(cid);
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = video_id_query_pairs(&self.id);
        if let Some(cid) = self.cid {
            params.push(("cid", cid.to_string()));
        }
        params
    }
}

/// `/x/stein/edgeinfo_v2` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InteractiveVideoInfoParams {
    id: VideoId,
    graph_version: u64,
    edge_id: Option<u64>,
}

impl InteractiveVideoInfoParams {
    pub fn from_aid(aid: Aid, graph_version: u64) -> BpiResult<Self> {
        Self::new(VideoId::Aid(aid), graph_version)
    }

    pub fn from_bvid(bvid: Bvid, graph_version: u64) -> BpiResult<Self> {
        Self::new(VideoId::Bvid(bvid), graph_version)
    }

    fn new(id: VideoId, graph_version: u64) -> BpiResult<Self> {
        Ok(Self {
            id,
            graph_version: validate_nonzero_u64("graph_version", graph_version)?,
            edge_id: None,
        })
    }

    pub fn edge_id(mut self, edge_id: u64) -> BpiResult<Self> {
        self.edge_id = Some(validate_nonzero_u64("edge_id", edge_id)?);
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("graph_version", self.graph_version.to_string())];
        params.extend(video_id_query_pairs(&self.id));
        if let Some(edge_id) = self.edge_id {
            params.push(("edge_id", edge_id.to_string()));
        }
        params
    }
}

pub(crate) fn video_id_query_pairs(id: &VideoId) -> Vec<(&'static str, String)> {
    match id {
        VideoId::Aid(aid) => vec![("aid", aid.to_string())],
        VideoId::Bvid(bvid) => vec![("bvid", bvid.to_string())],
    }
}

fn validate_nonzero_u32(field: &'static str, value: u32) -> BpiResult<u32> {
    if value == 0 {
        return Err(BpiError::invalid_parameter(field, "value must be non-zero"));
    }

    Ok(value)
}

fn validate_nonzero_u64(field: &'static str, value: u64) -> BpiResult<u64> {
    if value == 0 {
        return Err(BpiError::invalid_parameter(field, "value must be non-zero"));
    }

    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BpiError;
    use crate::ids::{Aid, Cid};

    #[test]
    fn video_view_params_serializes_bvid_query() -> Result<(), BpiError> {
        let params = VideoViewParams::from_bvid("BV1xx411c7mD".parse()?);

        assert_eq!(
            params.query_pairs(),
            vec![("bvid", "BV1xx411c7mD".to_string())]
        );
        Ok(())
    }

    #[test]
    fn video_view_params_serializes_aid_query() -> Result<(), BpiError> {
        let params = VideoViewParams::from_aid(Aid::new(170001)?);

        assert_eq!(params.query_pairs(), vec![("aid", "170001".to_string())]);
        Ok(())
    }

    #[test]
    fn video_detail_params_serializes_bvid_query_with_electric_flag() -> Result<(), BpiError> {
        let params = VideoDetailParams::from_bvid("BV1xx411c7mD".parse()?).need_elec(false);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("bvid", "BV1xx411c7mD".to_string()),
                ("need_elec", "0".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn video_page_list_params_serializes_aid_query() -> Result<(), BpiError> {
        let params = VideoPageListParams::from_aid(Aid::new(170001)?);

        assert_eq!(params.query_pairs(), vec![("aid", "170001".to_string())]);
        Ok(())
    }

    #[test]
    fn video_desc_params_serializes_bvid_query() -> Result<(), BpiError> {
        let params = VideoDescParams::from_bvid("BV1xx411c7mD".parse()?);

        assert_eq!(
            params.query_pairs(),
            vec![("bvid", "BV1xx411c7mD".to_string())]
        );
        Ok(())
    }

    #[test]
    fn video_play_url_params_serializes_aid_query_with_default_platform() -> Result<(), BpiError> {
        let params = VideoPlayUrlParams::from_aid(Aid::new(170001)?, Cid::new(180001)?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("cid", "180001".to_string()),
                ("avid", "170001".to_string()),
                ("platform", "pc".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn video_play_url_params_serializes_optional_playback_flags() -> Result<(), BpiError> {
        let params = VideoPlayUrlParams::from_bvid("BV1xx411c7mD".parse()?, Cid::new(180001)?)
            .quality(120)
            .format_flags(16 | 128)
            .format_version(0)
            .fourk(true)
            .high_quality(true)
            .try_look(false);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("cid", "180001".to_string()),
                ("bvid", "BV1xx411c7mD".to_string()),
                ("qn", "120".to_string()),
                ("fnval", "144".to_string()),
                ("fnver", "0".to_string()),
                ("fourk", "1".to_string()),
                ("platform", "pc".to_string()),
                ("high_quality", "1".to_string()),
                ("try_look", "0".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn video_online_total_params_serializes_bvid_and_cid_query() -> Result<(), BpiError> {
        let params = VideoOnlineTotalParams::from_bvid("BV1xx411c7mD".parse()?, Cid::new(62131)?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("cid", "62131".to_string()),
                ("bvid", "BV1xx411c7mD".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn video_player_info_params_serializes_optional_context() -> Result<(), BpiError> {
        let params = VideoPlayerInfoParams::from_aid(Aid::new(170001)?, Cid::new(180001)?)
            .season_id(42)?
            .ep_id(43)?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("cid", "180001".to_string()),
                ("aid", "170001".to_string()),
                ("season_id", "42".to_string()),
                ("ep_id", "43".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn video_homepage_recommendations_params_serializes_defaults() {
        let params = VideoHomepageRecommendationsParams::new();

        assert_eq!(
            params.query_pairs(),
            vec![
                ("fresh_type", "4".to_string()),
                ("ps", "12".to_string()),
                ("fresh_idx", "1".to_string()),
                ("fresh_idx_1h", "1".to_string()),
                ("brush", "1".to_string()),
                ("fetch_row", "1".to_string()),
            ]
        );
    }

    #[test]
    fn video_homepage_recommendations_params_rejects_oversized_page() {
        let err = VideoHomepageRecommendationsParams::new()
            .page_size(31)
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "ps", .. }
        ));
    }

    #[test]
    fn video_ai_summary_params_rejects_zero_up_mid() -> Result<(), BpiError> {
        let err = VideoAiSummaryParams::from_bvid("BV1xx411c7mD".parse()?, Cid::new(62131)?, 0)
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "up_mid",
                ..
            }
        ));
        Ok(())
    }

    #[test]
    fn video_tags_params_serializes_optional_cid() -> Result<(), BpiError> {
        let params = VideoTagsParams::from_bvid("BV1xx411c7mD".parse()?).cid(Cid::new(62131)?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("bvid", "BV1xx411c7mD".to_string()),
                ("cid", "62131".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn interactive_video_info_params_serializes_start_node() -> Result<(), BpiError> {
        let params = InteractiveVideoInfoParams::from_aid(Aid::new(114347430905959)?, 1273647)?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("graph_version", "1273647".to_string()),
                ("aid", "114347430905959".to_string())
            ]
        );
        Ok(())
    }
}
