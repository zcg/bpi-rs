# bpi-rs Agent API 索引

> 本文件由脚本从源码自动提取生成（`tools/gen_api_doc.py`），供 Agent 快速查阅：
> **模块 → 函数名 → HTTP 方法与 endpoint URL → 用途**。
> 函数签名与参数细节以源码为准；Endpoint 与文档细节可查 `docs/api-index.md`。
> 标注 ⚠️来源存疑 的条目表示该常量在本文件内找不到、跨文件兜底匹配，URL 可能不准，
> 请以源码为准核对后再使用。

## video

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `coin_status` | GET | `https://api.bilibili.com/x/web-interface/archive/coins` | 检查当前账号已给视频投出多少硬币。 |
| `like` | POST | `https://app.bilibili.com/x/v2/view/like` | 点赞或取消点赞视频，并返回可选的标准 payload 结果。 |
| `coin` | POST | `https://app.bilibili.com/x/v2/view/coin/add` | 给视频投币，并返回标准 payload 结果。 |
| `favorite` | POST | `https://api.bilibili.com/x/v3/fav/resource/deal` | 将视频添加到收藏夹，或从收藏夹中移除。 |
| `view` | GET | `https://api.bilibili.com/x/web-interface/view` | 按 AV ID 或 BV ID 获取 Web 视频详情。 |
| `detail` | GET | `https://api.bilibili.com/x/web-interface/view/detail` | 获取 Web 视频详情，包括标签和相关视频。 |
| `page_list` | GET | `https://api.bilibili.com/x/player/pagelist` | 获取视频的分 P/内容 ID。 |
| `desc` | GET | `https://api.bilibili.com/x/web-interface/archive/desc` | 获取纯文本视频简介。 |
| `play_url` | GET | `https://api.bilibili.com/x/player/wbi/playurl ⚠️来源存疑` | 按 AV ID 或 BV ID 以及分 P/内容 ID 获取已签名的 Web 播放 URL。 |
| `seasons_archives_list` | GET | `https://api.bilibili.com/x/polymer/web-space/seasons_archives_list ⚠️来源存疑` | 获取指定视频合集中的视频。 |
| `home_seasons_series` | GET | `https://api.bilibili.com/x/polymer/web-space/home/seasons_series ⚠️来源存疑` | 获取用户主页的合集和系列列表。 |
| `seasons_series_list` | GET | `https://api.bilibili.com/x/polymer/web-space/seasons_series_list ⚠️来源存疑` | 分页获取用户的合集和系列列表。 |
| `series_info` | GET | `https://api.bilibili.com/x/series/series ⚠️来源存疑` | 获取指定视频系列的元数据。 |
| `series_archives` | GET | `https://api.bilibili.com/x/series/archives ⚠️来源存疑` | 获取指定视频系列中的视频。 |
| `online_total` | GET | `https://api.bilibili.com/x/player/online/total ⚠️来源存疑` | 获取视频分 P 的在线人数计数。 |
| `player_info_v2` | GET | `https://api.bilibili.com/x/player/wbi/v2 ⚠️来源存疑` | 获取视频分 P 的 Web 播放器元数据。 |
| `subtitle` | GET | `-` | 下载并解析字幕正文（subtitle_url 指向的 JSON）。 |
| `related_videos` | GET | `https://api.bilibili.com/x/web-interface/archive/related ⚠️来源存疑` | 获取与某个视频相关的视频。 |
| `homepage_recommendations` | GET | `https://api.bilibili.com/x/web-interface/wbi/index/top/feed/rcmd ⚠️来源存疑` | 获取首页视频推荐。 |
| `ai_summary` | GET | `https://api.bilibili.com/x/web-interface/view/conclusion/get ⚠️来源存疑` | 获取视频的 AI 总结。 |
| `tags` | GET | `-` | 获取视频关联的标签。 |
| `interactive_video_info` | GET | `https://api.bilibili.com/x/stein/edgeinfo_v2 ⚠️来源存疑` | 获取互动视频节点的元数据。 |
| `has_like` | GET | `https://api.bilibili.com/x/web-interface/archive/has/like` | 查询当前账号近期是否给视频点过赞。 |
| `favoured` | GET | `https://api.bilibili.com/x/v2/fav/video/favoured` | 查询当前账号是否已收藏该视频。 |
| `triple` | POST | `https://api.bilibili.com/x/web-interface/archive/like/triple` | 对视频执行一键三连。 |
| `share` | POST | `https://api.bilibili.com/x/web-interface/share/add` | 上报一次视频分享，返回分享后的分享总数。 |
| `feed_dislike` | GET | `https://app.bilibili.com/x/feed/dislike` | 提交推荐卡片"不感兴趣"反馈（APP 端）。 |
| `feed_dislike_cancel` | GET | `https://app.bilibili.com/x/feed/dislike/cancel` | 取消推荐卡片"不感兴趣"反馈（APP 端）。 |
| `feed_index_app` | GET | `https://app.bilibili.com/x/v2/feed/index` | 获取 APP 端首页推荐流。 |
| `collection_deal` | POST | `https://api.bilibili.com/medialist/gateway/coll/resource/deal` | 使用双端收藏 endpoint 添加或移除视频收藏。 |
| `videoshot` | GET | `https://api.bilibili.com/x/player/videoshot` | 获取视频进度条预览雪碧图信息。 |
| `cover_preview` | GET | `https://api.bilibili.com/pvideo` | 获取用于封面预览的视频快照信息。 |
| `progress_bar` | GET | `https://bvc.bilivideo.com/pbp/data` | 获取高能进度条的弹幕趋势采样数据。 |
| `report_heartbeat` | POST | `https://api.bilibili.com/x/click-interface/web/heartbeat` | 上报一次视频播放心跳。 |
| `report_click` | POST | `https://api.bilibili.com/x/click-interface/click/web/h5` | 上报一次开始观看视频事件。 |
| `appeal_tags` | GET | `https://api.bilibili.com/x/web-interface/archive/appeal/tags` | 获取稿件投诉的可选类型。 |
| `tv_play_url` | GET | `https://api.bilibili.com/x/tv/playurl` | 获取 TV 投屏播放地址。 |
| `appeal_submit` | POST | `https://api.bilibili.com/x/web-interface/appeal/v2/submit` | 提交稿件投诉。 |
| `relation` | GET | `https://api.bilibili.com/x/web-interface/archive/relation` | 一次查询当前账号对稿件的点赞、投币、收藏与关注状态。 |
| `pgc_episode_community` | GET | `https://api.bilibili.com/pgc/season/episode/community` | 查询当前账号对 PGC 单集的互动状态与计数。 |
| `report_watch_progress` | POST | `https://api.bilibili.com/x/v2/history/report` | 上报视频观看进度并返回标准 payload 结果。 |
| `create_collection_series` | POST | `https://api.bilibili.com/x/series/series/createAndAddArchives` | 创建视频系列，并可选择向其中添加稿件。 |
| `delete_collection_series` | POST | `https://api.bilibili.com/x/series/series/delete` | 删除视频系列。 |
| `delete_collection_archives` | POST | `https://api.bilibili.com/x/series/series/delArchives` | 从视频系列中删除稿件。 |
| `add_collection_archives` | POST | `https://api.bilibili.com/x/series/series/addArchives` | 向视频系列中添加稿件。 |
| `update_collection_series` | POST | `https://api.bilibili.com/x/series/series/update` | 更新视频系列。 |

## video_ranking

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `popular_list` | GET | `https://api.bilibili.com/x/web-interface/popular ⚠️来源存疑` | 获取当前热门视频列表。 |
| `popular_series_list` | GET | `https://api.bilibili.com/x/web-interface/popular/series/list ⚠️来源存疑` | 获取全部每周热门系列条目。 |
| `popular_series_one` | GET | `https://api.bilibili.com/x/web-interface/popular/series/one ⚠️来源存疑` | 获取单个每周热门系列详情。 |
| `popular_precious` | GET | `https://api.bilibili.com/x/web-interface/popular/precious ⚠️来源存疑` | 获取精选必看热门视频。 |
| `ranking_list` | GET | `https://api.bilibili.com/x/web-interface/ranking/v2 ⚠️来源存疑` | 获取视频排行列表。 |
| `region_dynamic` | GET | `https://api.bilibili.com/x/web-interface/dynamic/region ⚠️来源存疑` | 获取分区最新视频列表。 |
| `region_tag_dynamic` | GET | `https://api.bilibili.com/x/web-interface/dynamic/tag ⚠️来源存疑` | 获取分区 tag 下的近期互动视频。 |
| `region_newlist` | GET | `https://api.bilibili.com/x/web-interface/newlist ⚠️来源存疑` | 获取分区近期投稿。 |
| `region_newlist_rank` | GET | `https://api.bilibili.com/x/web-interface/newlist_rank ⚠️来源存疑` | 获取分区近期投稿排行。 |

## user

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `card` | GET | `https://api.bilibili.com/x/web-interface/card` | 获取公开用户名片信息。 |
| `cards` | GET | `https://api.vc.bilibili.com/account/v1/user/cards` | 获取一个或多个用户的精简公开名片信息。 |
| `infos` | GET | `https://api.vc.bilibili.com/x/im/user_infos` | 获取一个或多个用户的详细公开批量信息。 |
| `album_count` | GET | `https://api.vc.bilibili.com/link_draw/v1/doc/upload_count` | 获取用户公开相簿投稿计数。 |
| `album_list` | GET | `https://api.vc.bilibili.com/link_draw/v1/doc/doc_list` | 获取用户的相簿列表。 |
| `bangumi_follow_list` | GET | `https://api.bilibili.com/x/space/bangumi/follow/list` | 获取公开用户追番或追剧的 season。 |
| `followings` | GET | `https://api.bilibili.com/x/relation/followings` | 获取公开会员关注的用户。 |
| `followers` | GET | `https://api.bilibili.com/x/relation/fans` | 获取关注公开会员的用户。 |
| `follow_tags` | GET | `https://api.bilibili.com/x/relation/tags` | 获取当前已认证会话的关注分组。 |
| `medal_wall` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/user/MedalWall` | 获取用户的公开粉丝勋章墙。 |
| `name_to_uid` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/name-to-uid` | 按公开显示名称查找会员 ID。 |
| `relation_stat` | GET | `https://api.bilibili.com/x/relation/stat` | 获取用户公开关系计数。 |
| `nav_stat` | GET | `https://api.bilibili.com/x/space/navnum` | 获取用户公开空间导航计数。 |
| `up_stat` | GET | `https://api.bilibili.com/x/space/upstat` | 获取用户公开创作者统计。 |
| `space_info` | GET | `https://api.bilibili.com/x/space/wbi/acc/info` | 获取公开用户空间信息。 |
| `space_notice` | GET | `https://api.bilibili.com/x/space/notice` | 获取用户公开空间公告。 |
| `uploaded_videos` | GET | `https://api.bilibili.com/x/space/wbi/arc/search` | 获取用户公开空间中上传的视频。 |
| `join_contract` | POST | `https://api.bilibili.com/x/v1/contract/add_contract` | 加入 UP 主的老粉计划。 |
| `send_contract_message` | POST | `https://api.bilibili.com/x/v1/contract/add_message` | 向 UP 主发送老粉计划留言。 |
| `update_profile_app` | POST | `-` | 修改个人资料（昵称 / 签名 / 性别 / 生日），自动生成 APP 签名。 |
| `space_privacy_setting` | GET | `https://api.bilibili.com/x/space/setting/app` | 查询当前账号的空间隐私设置。 |
| `modify_space_privacy` | POST | `https://api.bilibili.com/x/space/privacy/batch/modify` | 批量修改空间隐私设置。 |
| `recent_coin_videos` | GET | `https://api.bilibili.com/x/space/coin/video` | 查询用户最近投币的视频。 |
| `recent_like_videos` | GET | `https://api.bilibili.com/x/space/like/video` | 查询用户最近点赞的视频。 |
| `followed_uppers` | GET | `https://api.bilibili.com/x/relation/followings/followed_upper` | 查询关注的 UP 中有哪些也关注了目标用户。 |
| `relation_detail` | GET | `https://api.bilibili.com/x/relation` | 查询与目标用户的关注关系。 |
| `report_member` | POST | `https://space.bilibili.com/ajax/report/add` | 举报用户。 |
| `up_realname` | GET | `https://api.bilibili.com/x/member/app/up/realname` | 查询 UP 主的实名认证信息（需 APP access_key 与 APP 签名）。 |
| `up_realname_signed` | - | `-` | 查询 UP 主的实名认证信息，自动生成 APP 签名。 |
| `update_profile` | POST | `https://api.bilibili.com/x/member/web/update` | 修改当前账号的个人信息。 |
| `update_face` | POST | `https://api.bilibili.com/x/member/web/face/update` | 修改当前账号的头像。 |
| `set_space_notice` | POST | `https://api.bilibili.com/x/space/notice/set` | 设置用户空间公告并返回标准 payload 结果。 |
| `relations` | GET | `https://api.bilibili.com/x/relation/relations` | 批量查询当前账号与多个用户的关系。 |
| `followings_search` | GET | `https://api.bilibili.com/x/relation/followings/search` | 在指定用户的关注明细中按昵称搜索。 |
| `same_followings` | GET | `https://api.bilibili.com/x/relation/same/followings` | 查询当前账号与目标用户的共同关注。 |
| `whispers` | GET | `https://api.bilibili.com/x/relation/whispers` | 查询当前账号的悄悄关注明细。 |
| `friends` | GET | `https://api.bilibili.com/x/relation/friends` | 查询当前账号的互相关注明细。 |
| `top_archive` | GET | `https://api.bilibili.com/x/space/top/arc` | 查询用户的置顶视频。 |
| `set_top_archive` | POST | `https://api.bilibili.com/x/space/top/arc/set` | 设置当前账号的置顶视频。 |
| `cancel_top_archive` | POST | `https://api.bilibili.com/x/space/top/arc/cancel` | 取消当前账号的置顶视频。 |
| `masterpieces` | GET | `https://api.bilibili.com/x/space/masterpiece` | 查询用户的代表作视频列表。 |
| `add_masterpiece` | POST | `https://api.bilibili.com/x/space/masterpiece/add` | 添加一个代表作视频。 |
| `cancel_masterpiece` | POST | `https://api.bilibili.com/x/space/masterpiece/cancel` | 删除一个代表作视频。 |
| `space_tags` | GET | `https://api.bilibili.com/x/space/acc/tags` | 查询用户的个人 TAG。 |
| `set_space_tags` | POST | `https://api.bilibili.com/x/space/acc/tags/set` | 设置当前账号的个人 TAG。 |
| `space_reservations` | GET | `https://api.bilibili.com/x/space/reservation` | 获取用户空间的预约列表。 |
| `tag_sub_list` | GET | `https://api.bilibili.com/x/space/tag/sub/list` | 获取用户关注的 TAG / 话题列表（需要登录）。 |
| `modify_relation` | POST | `https://api.bilibili.com/x/relation/modify` | 修改用户关系并返回标准 payload 结果。 |
| `blacklist` | GET | `https://api.bilibili.com/x/relation/blacks` | 获取当前账号的黑名单列表。 |
| `tag_members` | GET | `https://api.bilibili.com/x/relation/tag` | 获取指定关注分组下的用户列表。 |
| `add_special_follow` | POST | `https://api.bilibili.com/x/relation/tag/special/add` | 添加特别关注。 |
| `remove_special_follow` | POST | `https://api.bilibili.com/x/relation/tag/special/del` | 移除特别关注。 |
| `sort_tags` | POST | `https://api.bilibili.com/x/relation/tags/update_sort` | 更新关注分组的排序。 |
| `special_follow_list` | GET | `https://api.bilibili.com/x/relation/tag/special` | 获取当前账号的特别关注列表。 |
| `user_tag` | GET | `https://api.bilibili.com/x/relation/tag/user` | 查询目标用户被分在了哪个关注分组。 |
| `create_group_tag` | POST | `https://api.bilibili.com/x/relation/tag/create` |  |
| `update_group_tag` | POST | `https://api.bilibili.com/x/relation/tag/update` |  |
| `delete_group_tag` | POST | `https://api.bilibili.com/x/relation/tag/del` |  |
| `add_group_users_to_tags` | POST | `https://api.bilibili.com/x/relation/tags/addUsers` |  |
| `remove_group_users` | POST | `https://api.bilibili.com/x/relation/tags/addUsers` |  |
| `copy_group_users_to_tags` | POST | `https://api.bilibili.com/x/relation/tags/copyUsers` |  |
| `move_group_users_to_tags` | POST | `https://api.bilibili.com/x/relation/tags/moveUsers` |  |

## login

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `nav` | GET | `https://api.bilibili.com/x/web-interface/nav` | 获取当前会话的导航/登录状态。 |
| `stat` | GET | `https://api.bilibili.com/x/web-interface/nav/stat` | 获取当前已认证用户的关注数、粉丝数和动态数。 |
| `coin` | GET | `https://account.bilibili.com/site/getCoin` | 获取当前已认证账号的硬币余额。 |
| `today_coin_exp` | GET | `https://api.bilibili.com/x/web-interface/coin/today/exp` | 获取今天通过投币操作获得的经验值。 |
| `daily_reward` | GET | `https://api.bilibili.com/x/member/web/exp/reward` | 获取当前已认证账号的每日奖励完成状态。 |
| `account_info` | GET | `https://api.bilibili.com/x/member/web/account` | 获取当前已认证账号的个人资料。 |
| `vip_info` | GET | `https://api.bilibili.com/x/vip/web/user/info` | 获取当前已认证账号的 VIP 状态。 |
| `notice` | GET | `https://api.bilibili.com/x/safecenter/login_notice` | 获取已认证账号的指定登录通知。 |
| `log` | GET | `https://api.bilibili.com/x/member/web/login/log` | 获取已认证账号的近期登录日志条目。 |
| `generate_captcha` | GET | `https://passport.bilibili.com/x/passport-login/captcha` | 为登录流程生成 Geetest 验证码挑战。 |
| `qr_generate` | GET | `https://passport.bilibili.com/x/passport-login/web/qrcode/generate` | 生成 QR 登录 URL 和临时轮询 key。 |
| `qr_poll` | GET | `https://passport.bilibili.com/x/passport-login/web/qrcode/poll` | 轮询 QR 登录状态。 |
| `cookie_info` | GET | `https://passport.bilibili.com/x/passport-login/web/cookie/info` | 检查当前 Cookie 是否需要刷新。 |
| `refresh_csrf` | GET | `-` | 访问 correspond 页面并提取实时刷新口令 refresh_csrf。 |
| `cookie_refresh` | POST | `https://passport.bilibili.com/x/passport-login/web/cookie/refresh` | 刷新 Cookie 并返回新的持久化刷新口令。 |
| `confirm_refresh` | POST | `https://passport.bilibili.com/x/passport-login/web/confirm/refresh` | 确认刷新，使旧的持久化刷新口令失效。 |
| `logout` | POST | `https://passport.bilibili.com/login/exit/v2` | 登出当前 Web 会话并返回标准 payload 结果。 |
| `app_sms_code` | POST | `https://passport.bilibili.com/x/passport-login/sms/send` | 发送 APP 端短信验证码。 |
| `login_with_app_sms` | POST | `https://passport.bilibili.com/x/passport-login/login/sms` | 使用短信验证码登录（APP 端）。 |
| `oauth2_access_token` | POST | `https://passport.bilibili.com/x/passport-login/oauth2/access_token` | 用授权码换取 access_token 完成风控登录。 |
| `login_with_app_password` | POST | `https://passport.bilibili.com/x/passport-login/oauth2/login` | 使用密码登录（APP 端）。 |
| `web_key` | GET | `https://passport.bilibili.com/x/passport-login/web/key` | 获取密码登录用的 RSA 公钥与盐值。 |
| `login_with_password` | POST | `https://passport.bilibili.com/x/passport-login/web/login` | 提交密码登录表单。 |
| `country_list` | GET | `https://passport.bilibili.com/web/generic/country/list` | 获取国家与地区区号列表。 |
| `send_sms_code` | POST | `https://passport.bilibili.com/x/passport-login/web/sms/send` | 发送短信验证码（Web端） |
| `login_with_sms` | POST | `https://passport.bilibili.com/x/passport-login/web/login/sms` | 短信登录 |
| `tv_qr_generate` | POST | `https://passport.bilibili.com/x/passport-tv-login/qrcode/auth_code` | 申请 TV 端登录二维码。 |
| `tv_qr_poll` | POST | `https://passport.bilibili.com/x/passport-tv-login/qrcode/poll` | 轮询 TV 端扫码状态，成功后返回 access_token 等 APP 端凭据。 |
| `safe_center_info` | GET | `https://passport.bilibili.com/x/safecenter/user/info` | 查询安全中心里的账号信息（用于风控验证）。 |
| `login_devices` | GET | `https://passport.bilibili.com/x/safecenter/user_login_devices` | 查询当前账号的登录设备列表。 |
| `safe_center_get_info` | GET | `https://passport.bilibili.com/x/safecenter/user/info` | 获取风控验证需要的账号信息。 |
| `pre_capture` | POST | `https://passport.bilibili.com/x/safecenter/captcha/pre` | 申请人机验证，返回极验参数供风控短信发送回填。 |
| `safe_center_sms_code` | POST | `https://passport.bilibili.com/x/safecenter/common/sms/send` | 发送风控短信验证码。 |
| `safe_center_sms_verify` | POST | `https://passport.bilibili.com/x/safecenter/login/tel/verify` | 提交风控短信验证码，成功后返回 OAuth 授权码。 |
| `coin_log` | GET | `https://api.bilibili.com/x/member/web/coin/log` | 查询当前账号的硬币变化记录。 |
| `exp_log` | GET | `https://api.bilibili.com/x/member/web/exp/log` | 查询当前账号最近一周的经验记录。 |
| `moral_log` | GET | `https://api.bilibili.com/x/member/web/moral/log` | 查询当前账号最近一周的节操记录。 |
| `realname_status` | GET | `https://api.bilibili.com/x/member/realname/status` | 查询当前账号的实名认证状态。 |
| `realname_apply_status` | GET | `https://api.bilibili.com/x/member/realname/apply/status` | 查询当前账号的实名认证详细信息。 |
| `account_safe` | GET | `https://passport.bilibili.com/web/site/user/info` | 查询当前账号的安全情况。 |
| `update_user_sign` | POST | `https://api.bilibili.com/x/member/web/sign/update` | 更新会员中心用户签名并返回标准 payload 结果。 |

## live

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `area_list` | GET | `https://api.live.bilibili.com/room/v1/Area/getList` | 获取全部直播分区分类。 |
| `room_info` | GET | `https://api.live.bilibili.com/room/v1/Room/get_info` | 按真实房间 ID 获取公开房间信息。 |
| `stream` | GET | `https://api.live.bilibili.com/room/v1/Room/playUrl` | 按真实房间 ID 获取直播流 URL。 |
| `recommend` | GET | `https://api.live.bilibili.com/xlive/web-interface/v1/webMain/getMoreRecList` | 获取 Web 首页直播推荐列表（滚动分页，每页约 12 条，page 从 0 起）。 |
| `version` | GET | `https://api.live.bilibili.com/xlive/app-blink/v1/liveVersionInfo/getHomePageLiveVersion` | 获取当前 PC 直播客户端版本元数据。 |
| `gift_types` | GET | `https://api.live.bilibili.com/gift/v1/master/getGiftTypes` | 获取已登录账号的直播礼物类型列表。 |
| `room_gift_list` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/giftPanel/roomGiftList` | 获取直播间礼物面板。 |
| `blind_gift_info` | GET | `https://api.live.bilibili.com/xlive/general-interface/v1/blindFirstWin/getInfo` | 获取盲盒礼物概率详情。 |
| `danmu_info` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getDanmuInfo` | 获取直播 WebSocket 弹幕 token 和主机信息。 |
| `emoticons` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/v2/emoticon/GetEmoticons` | 获取直播间表情包。 |
| `lottery_info` | GET | `https://api.live.bilibili.com/xlive/lottery-interface/v1/lottery/getLotteryInfoWeb` | 获取直播间抽奖信息。 |
| `my_medals` | GET | `https://api.live.bilibili.com/xlive/app-ucenter/v1/user/GetMyMedals` | 获取当前账号的直播粉丝勋章。 |
| `follow_up_list` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/user/following` | 获取已关注主播及其直播状态。 |
| `follow_up_web_list` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/v1/xfetter/GetWebList` | 获取当前正在直播的已关注主播。 |
| `replay_list` | GET | `https://api.live.bilibili.com/xlive/app-blink/v1/anchorVideo/AnchorGetReplayList` | 获取当前账号的直播回放列表。 |
| `guard_list` | GET | `https://api.live.bilibili.com/xlive/app-room/v2/guardTab/topListNew` | 获取直播间的大航海成员。 |
| `silent_users` | POST | `https://api.live.bilibili.com/xlive/web-ucenter/v1/banned/GetSilentUserList` | 获取直播间禁言用户。 |
| `banned_users` | GET | `https://api.live.bilibili.com/xlive/app-ucenter/v2/xbanned/banned/GetBlackList` | 获取直播主播的封禁用户。 |
| `shield_keywords` | POST | `https://api.live.bilibili.com/xlive/app-ucenter/v1/banned/GetShieldKeywordList` | 获取直播间屏蔽关键词。 |
| `web_heart_beat` | GET | `https://live-trace.bilibili.com/xlive/rdata-interface/v1/heartbeat/webHeartBeat` | 发送用于直播遥测的 Web 心跳。 |
| `live_send_danmu` | POST | `https://api.live.bilibili.com/msg/send` | 发送直播间弹幕 |
| `room_id_by_uid` | GET | `https://api.live.bilibili.com/room/v2/Room/room_id_by_uid` | 按主播 mid 反查真实房间号。 |
| `area_room_list` | GET | `https://api.live.bilibili.com/room/v3/area/getRoomList` | 分区房间列表（支持父分区/子分区/分类过滤与翻页）。 |
| `web_area_list` | GET | `https://api.live.bilibili.com/xlive/web-interface/v1/index/getWebAreaList` | 新版直播分区树（Web 端口径，含 115 个子分区）。 |
| `area_live_room_count` | GET | `https://api.live.bilibili.com/room/v1/Area/getLiveRoomCountByAreaID` | 某分区当前开播房间数。 |
| `hover_info` | GET | `https://api.live.bilibili.com/room/v2/Index/getHoverInfo` | 分区悬浮推荐（导航栏 hover 出的分区列表与 Banner）。 |
| `off_live_list` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getOffLiveList` | 下播推荐列表。 |
| `hot_rank_list` | GET | `https://api.live.bilibili.com/xlive/web-interface/v1/index/getHotRankList` | 直播热门榜（实测匿名返回 100 条）。 |
| `navigate` | GET | `https://api.live.bilibili.com/room/v2/Index/getNavigate` | 直播首页导航分区列表。 |
| `home_page_config` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/v1/room/GetHomePageConfig` | 直播间首页配置（弹幕标签、弹幕屏开关等）。 |
| `revenue_md5` | GET | `https://api.live.bilibili.com/xlive/general-interface/v1/content/getRevenueMd5` | 财富等级资源配置 md5。 |
| `rtc_timestamp` | GET | `https://api.live.bilibili.com/xlive/open-interface/v1/rtc/getTimestamp` | 服务器时间戳（秒 + 毫秒），用于校准本地时钟。 |
| `query_resource` | GET | `https://api.live.bilibili.com/xlive/open-interface/v1/query_resource` | 勋章/大航海等 UI 资源版本表。 |
| `get_info_by_room` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getInfoByRoom` | 获取直播间信息（标题、简介等）。 |
| `user_info` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/user/get_user_info` | 获取当前账号的直播用户等级等信息。 |
| `gift_bag_list` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/gift/bag_list` | 获取当前账号的礼物包裹。 |
| `fans_medal_panel` | GET | `https://api.live.bilibili.com/xlive/app-ucenter/v1/fansMedal/panel` | 获取粉丝牌面板。 |
| `live_info` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/user/live_info` | 获取当前账号的粉丝牌、粉丝勋章、大航海等数据。 |
| `half_initial` | POST | `https://api.live.bilibili.com/xlive/fuxi-interface/general/half/initial` | 获取当前账号在某房间的大航海信息（等级、经验等）。 |
| `popular_ticket` | GET | `https://api.live.bilibili.com/xlive/general-interface/v1/rank/getUserPopularTicketsNum` | 获取当前账号在直播间的剩余人气票数量。 |
| `tab_room_gift_list` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/giftPanel/tabRoomGiftList` | 获取房间的特殊礼物列表（特权/定制）。 |
| `gift_config` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/giftPanel/giftConfig` | 获取全部礼物配置信息。 |
| `live_anchor` | GET | `https://api.live.bilibili.com/xlive/app-interface/v1/relation/liveAnchor` | 获取关注列表中正在直播的主播信息。 |
| `unlive_anchor` | GET | `https://api.live.bilibili.com/xlive/app-interface/v1/relation/unliveAnchor` | 获取关注列表中未在直播的主播信息。 |
| `medal_rank` | GET | `https://api.live.bilibili.com/rankdb/v1/RoomRank/webMedalRank` | 获取粉丝勋章排行榜。 |
| `seven_rank` | GET | `https://api.live.bilibili.com/rankdb/v1/RoomRank/webSevenRank` | 获取直播间七日榜。 |
| `online_gold_rank` | GET | `https://api.live.bilibili.com/xlive/general-interface/v1/rank/getOnlineGoldRank` | 获取直播间高能榜（在线金榜）。 |
| `user_guards` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/user/guards` | 获取当前账号开通的大航海列表。 |
| `feed_index` | GET | `https://api.live.bilibili.com/xlive/app-interface/v2/index/feed` | 获取 APP 端直播首页推荐流。 |
| `area_list_app` | GET | `https://api.live.bilibili.com/xlive/app-interface/v2/index/getAreaList` | 获取 APP 端直播分区列表。 |
| `search_live` | GET | `https://api.live.bilibili.com/xlive/app-interface/v2/search_live` | 搜索直播间或主播。 |
| `second_list` | GET | `https://api.live.bilibili.com/xlive/app-interface/v2/second/getList` | 获取分区直播列表。 |
| `fav_tag` | GET | `https://api.live.bilibili.com/xlive/app-interface/v2/second/get_fav_tag` | 获取常用（收藏）分区标签。 |
| `room_area_list` | GET | `https://api.live.bilibili.com/room/v1/Area/getList` | 获取直播间分区列表。 |
| `set_fav_tag` | POST | `https://api.live.bilibili.com/xlive/app-interface/v2/second/set_fav_tag` | 设置常用（收藏）分区标签。 |
| `live_create_room` | POST | `https://api.live.bilibili.com/xlive/app-blink/v1/preLive/CreateRoom` | 开通直播间 |
| `live_update_room_info` | POST | `https://api.live.bilibili.com/room/v1/Room/update` | 更新直播间信息 |
| `live_fetch_web_up_stream_addr` | POST | `https://api.live.bilibili.com/xlive/app-blink/v1/live/FetchWebUpStreamAddr` | 获取网页 link 中心推流地址 |
| `live_web_center_start` | POST | `https://api.live.bilibili.com/xlive/app-blink/v1/streaming/WebLiveCenterStartLive` | 网页 link 中心开始直播（第三方软件开播，WBI 签名） |
| `live_stop` | POST | `https://api.live.bilibili.com/room/v1/Room/stopLive` | 关闭直播 |
| `live_update_pre_live_info` | POST | `https://api.live.bilibili.com/xlive/app-blink/v1/preLive/UpdatePreLiveInfo` | 预更新直播间信息 |
| `live_update_room_news` | POST | `https://api.live.bilibili.com/xlive/app-blink/v1/index/updateRoomNews` | 更新直播间公告 |
| `connect` | - | `-` | 建立直播间弹幕连接（ensure_buvid → danmu_info → WS → AUTH，等待认证通过）。 |
| `recv` | - | `-` | 读取下一条弹幕消息。 |
| `close` | GET | `-` | 关闭连接（停止心跳）。 |
| `message_stream` | GET | `-` | 建立直播间实时弹幕连接（message_stream）。 |
| `h5_room_info` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getH5InfoByRoom` | 获取直播间 H5 详情（房间与主播信息）。 |
| `user_in_room_info` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getInfoByUser` | 获取当前账号在直播间内的信息（勋章、屏蔽设置等）。 |
| `room_entry_action` | POST | `https://api.live.bilibili.com/xlive/web-room/v1/index/roomEntryAction` | 上报进入直播间事件。 |
| `super_chat_list` | GET | `https://api.live.bilibili.com/av/v1/SuperChat/getMessageList` | 获取直播间的醒目留言（SC）列表。 |
| `contribution_rank` | GET | `https://api.live.bilibili.com/xlive/general-interface/v1/rank/queryContributionRank` | 获取直播间高能榜（贡献榜）。 |
| `report_danmaku` | POST | `https://api.live.bilibili.com/xlive/web-ucenter/v1/dMReport/Report` | 举报直播弹幕。 |
| `guard_card_all` | GET | `https://api.live.bilibili.com/xlive/app-ucenter/v1/guard/MainGuardCardAll` | 获取主播的大航海（舰长/提督/总督）列表。 |
| `set_silent_level` | POST | `https://api.live.bilibili.com/liveact/user_silent` | 设置直播间弹幕屏蔽等级。 |
| `shield_user` | POST | `https://api.live.bilibili.com/liveact/shield_user` | 屏蔽或取消屏蔽某用户的直播弹幕。 |
| `like_report` | POST | `https://api.live.bilibili.com/xlive/app-ucenter/v1/like_info_v3/like/likeReportV3` | 上报一次直播间点赞。 |
| `report_super_chat` | POST | `https://api.live.bilibili.com/av/v1/SuperChat/report` | 举报一条醒目留言（SC）。 |
| `feedback` | GET | `https://api.live.bilibili.com/xlive/app-interface/v2/index/feedback` | 对直播推荐内容提交"不感兴趣"反馈。 |
| `room_play_info` | GET | `https://api.live.bilibili.com/xlive/web-room/v2/index/getRoomPlayInfo` | 获取新版直播间播放信息，包含多协议、多格式的流地址。 |
| `room_init` | GET | `https://api.live.bilibili.com/room/v1/Room/room_init` | 获取直播间页面初始化信息，可用于把短号解析为真实房间号。 |
| `room_info_old` | GET | `https://api.live.bilibili.com/room/v1/Room/getRoomInfoOld` | 查询用户对应的直播间状态。 |
| `room_status_by_uids` | GET | `https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids` | 批量查询多个主播的直播间状态。 |
| `room_base_info` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getRoomBaseInfo` | 批量获取直播间基本信息。 |
| `master_info` | GET | `https://api.live.bilibili.com/live_user/v1/Master/info` | 获取主播资料与粉丝数。 |
| `anchor_in_room` | GET | `https://api.live.bilibili.com/live_user/v1/UserInfo/get_anchor_in_room` | 获取直播间内的主播信息。 |
| `danmaku_history` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/dM/gethistory` | 获取直播间最近的历史弹幕。 |
| `do_sign` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/v1/sign/DoSign` | 执行直播签到。 |
| `sign_info` | GET | `https://api.live.bilibili.com/xlive/web-ucenter/v1/sign/WebGetSignInfo` | 查询本月直播签到信息。 |
| `last_month_sign_days` | GET | `https://api.live.bilibili.com/sign/getLastMonthSignDays` | 查询上月直播签到天数。 |
| `unban_user` | POST | `https://api.live.bilibili.com/banned_service/v1/Silent/del_room_block_user` | 解除直播间内某条禁言记录。 |
| `live_add_silent_user` | POST | `https://api.live.bilibili.com/xlive/web-ucenter/v1/banned/AddSilentUser` | 禁言观众 |
| `live_del_block_user` | POST | `https://api.live.bilibili.com/xlive/web-ucenter/v1/banned/DelSilentUser` | 解除禁言 |
| `live_add_banned_user` | POST | `https://api.live.bilibili.com/xlive/app-ucenter/v2/xbanned/banned/AddBlack` | 拉黑观众 |
| `live_del_banned_user` | POST | `https://api.live.bilibili.com/xlive/app-ucenter/v2/xbanned/banned/DelBlack` | 解除拉黑 |
| `live_add_shield_keyword` | POST | `https://api.live.bilibili.com/xlive/app-ucenter/v1/banned/AddShieldKeyword` | 添加屏蔽词 |
| `live_del_shield_keyword` | POST | `https://api.live.bilibili.com/xlive/app-ucenter/v1/banned/DelShieldKeyword` | 删除屏蔽词 |

## dynamic

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `like` | POST | `https://api.bilibili.com/x/dynamic/feed/dyn/thumb` | 点赞或取消点赞动态条目，并返回标准 payload 结果。 |
| `delete_draft` | POST | `https://api.vc.bilibili.com/dynamic_draft/v1/dynamic_draft/rm_draft` | 删除定时动态草稿，并返回标准 payload 结果。 |
| `set_top` | POST | `https://api.bilibili.com/x/dynamic/feed/space/set_top` | 将动态条目设为置顶，并返回标准 payload 结果。 |
| `remove_top` | POST | `https://api.bilibili.com/x/dynamic/feed/space/rm_top` | 移除动态条目的置顶状态，并返回标准 payload 结果。 |
| `all` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/all` | 获取已关注动态流。 |
| `check_new` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/all/update` | 检查动态流是否有新内容。 |
| `nav_feed` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/nav` | 获取导航动态流展示的动态条目。 |
| `feed_banner` | GET | `https://api.bilibili.com/x/dynamic/feed/dyn/banner` | 获取动态流 banner。 |
| `detail` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/detail` | 获取动态条目详情。 |
| `reactions` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/detail/reaction` | 获取动态条目的互动用户。 |
| `lottery_notice` | GET | `https://api.vc.bilibili.com/lottery_svr/v1/lottery_svr/lottery_notice` | 获取动态条目的抽奖通知详情。 |
| `forwards` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/detail/forward` | 获取动态条目的转发列表。 |
| `pics` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/detail/pic` | 获取动态条目的图片。 |
| `forward_item` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/detail/forward/item` | 获取被转发的动态条目。 |
| `live_users` | GET | `https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/w_live_users` | 获取当前正在直播的已关注用户。 |
| `up_users` | GET | `https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/w_dyn_uplist` | 获取有新动态内容的已关注用户。 |
| `recent_up` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/portal` | 获取最近更新的已关注用户。 |
| `upload_pic` | POST | `https://api.bilibili.com/x/dynamic/feed/draw/upload_bfs` | 上传动态图片并返回标准 payload 结果。 |
| `create_text` | POST | `https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/create` | 发布纯文本动态并返回标准 payload 结果。 |
| `create_complex` | POST | `https://api.bilibili.com/x/dynamic/feed/create/dyn` | 发布复杂动态并返回标准 payload 结果。 |
| `space_feed` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/space` | 获取指定用户的空间动态流。 |
| `mention_search` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/mention/search` | 按关键词搜索可 @ 的用户。 |
| `up_list` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/uplist` | 获取关注的 UP 面板（分页）。 |
| `space_search` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/space/search` | 搜索指定用户的动态。 |
| `topic_fold` | GET | `https://api.bilibili.com/x/topic/web/details/fold` | 获取话题折叠动态列表。 |
| `tribe_feed` | GET | `https://api.bilibili.com/x/tribee/v1/dyn/all` | 获取圈子（Tribe）动态列表。 |
| `topic_dynamics` | GET | `https://api.vc.bilibili.com/topic_svr/v1/topic_svr/fetch_dynamics` | 获取话题下包含置顶及热门的动态列表。 |
| `topic_history` | GET | `https://api.vc.bilibili.com/topic_svr/v1/topic_svr/topic_history` | 获取话题下的历史动态列表。 |
| `remove_dynamic` | POST | `https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/rm_dynamic` | 删除一条动态。 |
| `legacy_detail` | GET | `https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/get_dynamic_detail` | 获取旧版接口的特定动态卡片信息。 |
| `drafts` | GET | `https://api.vc.bilibili.com/dynamic_draft/v1/dynamic_draft/get_drafts` | 获取当前账号的定时动态草稿列表。 |
| `publish_draft_now` | POST | `https://api.vc.bilibili.com/dynamic_draft/v1/dynamic_draft/publish_now` | 立即发布一条定时动态草稿。 |
| `like_list` | GET | `https://api.vc.bilibili.com/dynamic_like/v1/dynamic_like/spec_item_likes` | 获取动态的点赞用户列表。 |
| `repost_list` | GET | `https://api.vc.bilibili.com/dynamic_repost/v1/dynamic_repost/repost_detail` | 获取动态的转发列表。 |
| `vote_info` | GET | `https://api.bilibili.com/x/vote/vote_info` | 获取投票详情。 |
| `do_vote` | POST | `https://api.bilibili.com/x/vote/do_vote` | 参与投票。 |
| `remove` | POST | `https://api.bilibili.com/x/dynamic/feed/operate/remove` | 使用新版接口删除动态。 |
| `reserve_click` | POST | `https://api.bilibili.com/x/dynamic/feed/reserve/click` | 点击动态中的预约按钮（预约或取消预约）。 |
| `space_reserve` | POST | `https://api.bilibili.com/x/space/reserve` | 在用户空间预约活动或直播。 |
| `space_reserve_cancel` | POST | `https://api.bilibili.com/x/space/reserve/cancel` | 取消用户空间预约。 |
| `report` | POST | `https://api.bilibili.com/x/dynamic/feed/dynamic_report/add` | 举报动态。 |
| `topic_recommendations` | GET | `https://api.bilibili.com/x/topic/web/dynamic/rcmd` | 获取发布动态时的推荐话题。 |
| `edit` | POST | `https://api.bilibili.com/x/dynamic/feed/edit/dyn` | 编辑已发布的动态。 |
| `set_private_pub` | POST | `https://api.bilibili.com/x/dynamic/feed/dyn/private_pub_setting` | 设置动态默认可见性（私密或公开发布）。 |
| `create_vote` | POST | `https://api.bilibili.com/x/vote/create` | 创建投票，返回新投票 ID。 |
| `update_vote` | POST | `https://api.bilibili.com/x/vote/update` | 更新投票。 |
| `followee_votes` | GET | `https://api.vc.bilibili.com/vote_svr/v1/vote_svr/followee_votes` | 查询关注者中参与某投票的记录。 |
| `create_reserve` | POST | `https://api.bilibili.com/x/new-reserve/up/reserve/create` | 创建直播或活动预约，返回预约 sid。 |
| `update_reserve` | POST | `https://api.bilibili.com/x/new-reserve/up/reserve/update` | 更新预约。 |
| `reserve_info` | GET | `https://api.bilibili.com/x/new-reserve/up/reserve/info` | 查询预约详情。 |

## comment

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `add` | POST | `https://api.bilibili.com/x/v2/reply/add` | 发布评论并返回标准 payload 结果。 |
| `like` | POST | `https://api.bilibili.com/x/v2/reply/action` | 点赞或取消点赞评论，并返回标准 payload 结果。 |
| `dislike` | POST | `https://api.bilibili.com/x/v2/reply/hate` | 点踩或取消点踩评论，并返回标准 payload 结果。 |
| `delete` | POST | `https://api.bilibili.com/x/v2/reply/del` | 删除评论并返回标准 payload 结果。 |
| `top` | POST | `https://api.bilibili.com/x/v2/reply/top` | 置顶或取消置顶评论，并返回标准 payload 结果。 |
| `report` | POST | `https://api.bilibili.com/x/v2/reply/report` | 举报评论并返回标准 payload 结果。 |
| `list` | GET | `https://api.bilibili.com/x/v2/reply` | 获取目标评论区的主评论列表。 |
| `replies` | GET | `https://api.bilibili.com/x/v2/reply/reply` | 获取根评论下的回复。 |
| `hot` | GET | `https://api.bilibili.com/x/v2/reply/hot` | 当 API 返回 payload 时，获取根评论下的热评。 |
| `count` | GET | `https://api.bilibili.com/x/v2/reply/count` | 获取目标评论区的评论总数。 |

## danmaku

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `send` | POST | `https://api.bilibili.com/x/v2/dm/post` | 发送视频弹幕 |
| `recall` | POST | `https://api.bilibili.com/x/dm/recall` | 撤回弹幕。 |
| `buy_adv` | POST | `https://api.bilibili.com/x/dm/adv/buy` | 购买高级弹幕发送权限。 |
| `thumbup` | POST | `https://api.bilibili.com/x/v2/dm/thumbup/add` | 点赞弹幕。 |
| `report` | POST | `https://api.bilibili.com/x/dm/report/add` | 举报弹幕。 |
| `edit_state` | POST | `https://api.bilibili.com/x/v2/dm/edit/state` | 保护或删除弹幕。 |
| `edit_pool` | POST | `https://api.bilibili.com/x/v2/dm/edit/pool` | 修改字幕池。 |
| `history_dates` | GET | `https://api.bilibili.com/x/v2/dm/history/index` | 查询某个月内有历史弹幕的日期。 |
| `snapshot` | GET | `https://api.bilibili.com/x/v2/dm/ajax` | 获取稿件的近期弹幕快照行。 |
| `thumbup_stats` | GET | `https://api.bilibili.com/x/v2/dm/thumbup/stats` | 查询指定弹幕 ID 的点赞统计。 |
| `adv_state` | GET | `https://api.bilibili.com/x/dm/adv/state` | 检查高级弹幕购买/发送状态。 |
| `dm_view` | GET | `https://api.bilibili.com/x/v2/dm/view` | 获取弹幕元数据（Web JSON 版 DmView）。 |
| `web_seg_proto` | GET | `https://api.bilibili.com/x/v2/dm/web/seg.so` | 获取实时 Web protobuf 弹幕分段字节。 |
| `web_seg_wbi_proto` | GET | `https://api.bilibili.com/x/v2/dm/wbi/web/seg.so` | 获取 WBI 签名的实时 Web protobuf 弹幕分段字节。 |
| `web_view_proto` | GET | `https://api.bilibili.com/x/v2/dm/web/view` | 获取 protobuf 弹幕 web-view 元数据字节。 |
| `mobile_seg_proto` | GET | `https://api.bilibili.com/x/v2/dm/list/seg.so` | 获取移动端 protobuf 弹幕分段字节。 |
| `web_history_seg_proto` | GET | `https://api.bilibili.com/x/v2/dm/web/history/seg.so` | 获取指定日期的历史 protobuf 弹幕分段字节。 |
| `history_xml_bytes` | GET | `https://api.bilibili.com/x/v2/dm/history` | 获取指定日期的原始压缩历史 XML 弹幕字节。 |
| `xml_list_so` | GET | `https://api.bilibili.com/x/v1/dm/list.so` | 从 /x/v1/dm/list.so 获取并解析实时 XML 弹幕。 |
| `xml_list` | - | `-` | 从 comment host 获取并解析实时 XML 弹幕。 |
| `filter_list` | GET | `https://api.bilibili.com/x/dm/filter/user` | 查询当前账号的云端弹幕屏蔽规则。 |
| `filter_add` | POST | `https://api.bilibili.com/x/dm/filter/user/add` | 添加一条云端弹幕屏蔽规则。 |
| `filter_delete` | POST | `https://api.bilibili.com/x/dm/filter/user/del` | 删除云端弹幕屏蔽规则。 |

## search

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `all` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/all/v2` | 执行综合搜索，一次返回视频、用户、番剧等多类结果。 |
| `square` | GET | `https://api.bilibili.com/x/web-interface/search/square` | 获取 Web 端热搜榜。 |
| `trending_ranking` | GET | `https://app.bilibili.com/x/v2/search/trending/ranking` | 获取 APP 端热搜榜。 |
| `recommend` | GET | `https://app.bilibili.com/x/v2/search/recommend` | 获取 APP 端搜索推荐词。 |
| `topic_pub_search` | GET | `https://app.bilibili.com/x/topic/pub/search` | 搜索发布动态时可选择的话题。 |
| `article` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索专栏结果。 |
| `bangumi` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索番剧结果。 |
| `bili_user` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索 Bilibili 用户结果。 |
| `live` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索合并的直播间和直播用户结果。 |
| `live_room` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索直播间结果。 |
| `live_user` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索直播用户结果。 |
| `movie` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索影视结果。 |
| `video` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/type` | 搜索视频结果。 |
| `default` | GET | `https://api.bilibili.com/x/web-interface/wbi/search/default` | 获取默认 Web 搜索内容。 |
| `suggest` | GET | `https://s.search.bilibili.com/main/suggest` | 获取搜索词建议。 |
| `hotwords` | GET | `https://s.search.bilibili.com/main/hotword` | 获取 Web 热词列表。 |
| `suggest_api` | GET | `https://api.bilibili.com/x/web-interface/suggest` | 搜索建议（api.bilibili.com 口径，带总数与游标）。 |

## fav

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `add_folder` | POST | `https://api.bilibili.com/x/v3/fav/folder/add` | 创建收藏夹并返回标准 payload 结果。 |
| `edit_folder` | POST | `https://api.bilibili.com/x/v3/fav/folder/edit` | 编辑收藏夹并返回标准 payload 结果。 |
| `delete_folders` | POST | `https://api.bilibili.com/x/v3/fav/folder/del` | 删除收藏夹并返回标准 payload 结果。 |
| `copy_resources` | POST | `https://api.bilibili.com/x/v3/fav/resource/copy` | 复制收藏资源并返回标准 payload 结果。 |
| `move_resources` | POST | `https://api.bilibili.com/x/v3/fav/resource/move` | 移动收藏资源并返回标准 payload 结果。 |
| `delete_resources` | POST | `https://api.bilibili.com/x/v3/fav/resource/batch-del` | 删除收藏资源并返回标准 payload 结果。 |
| `clean_resources` | POST | `https://api.bilibili.com/x/v3/fav/resource/clean` | 清理失效收藏资源并返回标准 payload 结果。 |
| `folder_info` | GET | `https://api.bilibili.com/x/v3/fav/folder/info` | 获取收藏夹元数据。 |
| `created_list` | GET | `https://api.bilibili.com/x/v3/fav/folder/created/list-all` | 获取用户创建的收藏夹。 |
| `collected_list` | GET | `https://api.bilibili.com/x/v3/fav/folder/collected/list` | 获取用户收藏的收藏夹。 |
| `resource_infos` | GET | `https://api.bilibili.com/x/v3/fav/resource/infos` | 获取多个收藏资源的信息。 |
| `list_detail` | GET | `https://api.bilibili.com/x/v3/fav/resource/list` | 获取收藏夹的详细资源列表。 |
| `resource_ids` | GET | `https://api.bilibili.com/x/v3/fav/resource/ids` | 获取收藏夹中的全部资源 ID。 |
| `media_list` | GET | `https://api.bilibili.com/x/v2/medialist/resource/list` | 获取播单（稍后再看/收藏夹）视频列表。 |
| `media_list_history` | POST | `https://api.bilibili.com/x/v1/medialist/history` | 上报播单观看历史位置。 |
| `space_fav` | GET | `https://api.bilibili.com/x/v3/fav/folder/space` | 获取用户空间收藏夹概览（APP 端接口）。 |
| `created_list_paged` | GET | `https://api.bilibili.com/x/v3/fav/folder/created/list` | 获取用户创建的分页收藏夹列表。 |
| `sort_folders` | POST | `https://api.bilibili.com/x/v3/fav/folder/sort` | 更新收藏夹排序。 |
| `sort_resources` | POST | `https://api.bilibili.com/x/v3/fav/resource/sort` | 更新收藏夹内容排序。 |
| `subscribe_folder` | POST | `https://api.bilibili.com/x/v3/fav/folder/fav` | 订阅他人的收藏夹。 |
| `unsubscribe_folder` | POST | `https://api.bilibili.com/x/v3/fav/folder/unfav` | 取消订阅他人的收藏夹。 |
| `subscribe_season` | POST | `https://api.bilibili.com/x/v3/fav/season/fav` | 订阅视频合集。 |
| `unsubscribe_season` | POST | `https://api.bilibili.com/x/v3/fav/season/unfav` | 取消订阅视频合集。 |
| `batch_deal` | POST | `https://api.bilibili.com/x/v3/fav/resource/batch-deal` | 批量选择收藏夹收藏或取消收藏视频。 |
| `unfav_all` | POST | `https://api.bilibili.com/x/v3/fav/resource/unfav-all` | 从所有收藏夹移除某个视频。 |
| `season_list` | GET | `https://api.bilibili.com/x/space/fav/season/list` | 获取已订阅合集的内容明细。 |

## historytoview

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `history_list` | GET | `https://api.bilibili.com/x/web-interface/history/cursor` | 获取账号历史记录。 |
| `history_shadow` | GET | `https://api.bilibili.com/x/v2/history/shadow` | 获取历史记录是否已禁用。 |
| `toview_list` | GET | `https://api.bilibili.com/x/v2/history/toview` | 获取账号稍后再看视频。 |
| `delete_history` | POST | `https://api.bilibili.com/x/v2/history/delete` | 删除历史记录条目并返回标准 payload 结果。 |
| `clear_history` | POST | `https://api.bilibili.com/x/v2/history/clear` | 清空全部历史记录条目并返回标准 payload 结果。 |
| `set_history_shadow` | POST | `https://api.bilibili.com/x/v2/history/shadow/set` | 启用或禁用历史记录，并返回标准 payload 结果。 |
| `search_history` | GET | `https://api.bilibili.com/x/web-interface/history/search` | 按关键词搜索历史记录。 |
| `copy_toview_to_folder` | POST | `https://api.bilibili.com/x/v2/history/toview/copy` | 把稍后再看中的视频复制到收藏夹。 |
| `move_toview_to_folder` | POST | `https://api.bilibili.com/x/v2/history/toview/move` | 把稍后再看中的视频移动到收藏夹。 |
| `toview_web_list` | GET | `https://api.bilibili.com/x/v2/history/toview/web` | 获取稍后再看列表（WBI 签名的新版接口）。 |
| `batch_delete_toview` | POST | `https://api.bilibili.com/x/v2/history/toview/v2/dels` | 批量删除稍后再看中的视频。 |
| `add_toview` | POST | `https://api.bilibili.com/x/v2/history/toview/add` | 将视频添加到稍后再看列表，并返回标准 payload 结果。 |
| `delete_toview` | POST | `https://api.bilibili.com/x/v2/history/toview/del` | 从稍后再看列表删除视频，并返回标准 payload 结果。 |
| `clear_toview` | POST | `https://api.bilibili.com/x/v2/history/toview/clear` | 清空稍后再看列表并返回标准 payload 结果。 |

## bangumi

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `info` | GET | `https://api.bilibili.com/pgc/review/user` | 按 media ID 获取 bangumi 媒体信息。 |
| `detail` | GET | `https://api.bilibili.com/pgc/view/web/season` | 按 season 或 episode ID 获取 bangumi 详情。 |
| `detail_by_season_id` | GET | `https://api.bilibili.com/pgc/view/web/season` | 按 season ID 获取 bangumi 详情。 |
| `detail_by_ep_id` | GET | `https://api.bilibili.com/pgc/view/web/season` | 按 episode ID 获取 bangumi 详情。 |
| `sections` | GET | `https://api.bilibili.com/pgc/web/season/section` | 按 season ID 获取 bangumi season 分区。 |
| `timeline` | GET | `https://api.bilibili.com/pgc/web/timeline` | 获取 bangumi 或影视时间线。 |
| `video_stream` | GET | `https://api.bilibili.com/pgc/player/web/playurl` | 获取 bangumi 视频流数据。 |
| `follow` | POST | `https://api.bilibili.com/pgc/web/follow/add` | 追番 bangumi season 并返回标准 payload 结果。 |
| `unfollow` | POST | `https://api.bilibili.com/pgc/web/follow/del` | 取消追番 bangumi season 并返回标准 payload 结果。 |
| `index` | GET | `https://api.bilibili.com/pgc/season/index/result` | 按默认筛选条件浏览番剧索引。 |
| `index_condition` | GET | `https://api.bilibili.com/pgc/season/index/condition` | 获取番剧索引的可用筛选条件。 |
| `rank` | GET | `https://api.bilibili.com/pgc/web/rank/list` | 获取 PGC 排行榜。 |
| `season_rank` | GET | `https://api.bilibili.com/pgc/season/rank/web/list` | 获取 PGC Season 排行榜。 |
| `user_status` | GET | `https://api.bilibili.com/pgc/view/web/season/user/status` | 查询当前账号对剧集的追番、付费与观看进度状态。 |
| `episode_info` | GET | `https://api.bilibili.com/pgc/season/episode/web/info` | 获取单集信息。 |
| `update_follow_status` | POST | `https://api.bilibili.com/pgc/web/follow/status/update` | 更新追番状态（想看/在看/看过）。 |
| `review_list` | GET | `-` | 获取剧集的长评或短评列表。 |
| `post_short_review` | POST | `https://api.bilibili.com/pgc/review/short/post` | 发布剧集短评。 |
| `modify_short_review` | POST | `https://api.bilibili.com/pgc/review/short/modify` | 修改已发布的剧集短评。 |
| `delete_short_review` | POST | `https://api.bilibili.com/pgc/review/short/del` | 删除已发布的剧集短评。 |
| `like_review` | POST | `https://api.bilibili.com/pgc/review/action/like` | 点赞剧集点评。 |
| `dislike_review` | POST | `https://api.bilibili.com/pgc/review/action/dislike` | 点踩剧集点评。 |
| `timeline_global` | GET | `https://bangumi.bilibili.com/web_api/timeline_global` | 全站周番更新时间表（按天分组）。 |

## cheese

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `info` | GET | `https://api.bilibili.com/pugv/view/web/season` | 按 season 或 episode ID 获取课堂课程信息。 |
| `info_by_season_id` | GET | `https://api.bilibili.com/pugv/view/web/season` | 按 season ID 获取课堂课程信息。 |
| `info_by_ep_id` | GET | `https://api.bilibili.com/pugv/view/web/season` | 按 episode ID 获取课堂课程信息。 |
| `ep_list` | GET | `https://api.bilibili.com/pugv/view/web/ep/list` | 获取课堂课程 episode 列表。 |
| `video_stream` | GET | `https://api.bilibili.com/pugv/player/web/playurl` | 获取课堂课程视频流数据。 |
| `fav_list` | GET | `https://api.bilibili.com/pugv/app/web/favorite/page` | 获取用户收藏的课程列表。 |
| `add_fav` | POST | `https://api.bilibili.com/pugv/app/web/favorite/add` | 收藏课程。 |
| `del_fav` | POST | `https://api.bilibili.com/pugv/app/web/favorite/del` | 取消收藏课程。 |
| `space_cheese` | GET | `https://api.bilibili.com/pugv/app/web/season/page` | 获取用户空间中的课程列表。 |

## article

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `like` | POST | `https://api.bilibili.com/x/article/like` | 点赞或取消点赞专栏，并返回标准 payload 结果。 |
| `coin` | POST | `https://api.bilibili.com/x/web-interface/coin/add` | 给专栏投币并返回标准 payload 结果。 |
| `favorite` | POST | `https://api.bilibili.com/x/article/favorites/add` | 收藏专栏并返回标准 payload 结果。 |
| `unfavorite` | POST | `https://api.bilibili.com/x/article/favorites/del` | 从收藏中移除专栏，并返回标准 payload 结果。 |
| `info` | GET | `https://api.bilibili.com/x/article/viewinfo` | 获取专栏概要信息。 |
| `view` | GET | `https://api.bilibili.com/x/article/view` | 获取专栏内容。 |
| `cards` | GET | `https://api.bilibili.com/x/article/cards` | 获取专栏内容引用的专栏、视频或直播卡片。 |
| `articles` | GET | `https://api.bilibili.com/x/article/list/web/articles` | 获取专栏列表信息。 |
| `space_articles` | GET | `https://api.bilibili.com/x/space/wbi/article` | 获取用户的专栏文章列表（WBI 签名）。 |
| `up_lists` | GET | `https://api.bilibili.com/x/article/up/lists` | 获取用户的专栏文集列表。 |

## audio

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `favorite` | POST | `https://api.bilibili.com/medialist/gateway/coll/resource/deal` | 将音频歌曲添加到收藏夹，或从收藏夹中移除。 |
| `collect` | POST | `https://www.bilibili.com/audio/music-service-c/web/collections/songs-coll` | 将音频歌曲添加到合集。 |
| `coin` | POST | `https://www.bilibili.com/audio/music-service-c/web/coin/add` | 给音频歌曲投币并返回标准 payload 结果。 |
| `info` | GET | `https://www.bilibili.com/audio/music-service-c/web/song/info` | 获取音频条目的基本信息。 |
| `tags` | GET | `https://www.bilibili.com/audio/music-service-c/web/tag/song` | 获取音频条目的标签。 |
| `members` | GET | `https://www.bilibili.com/audio/music-service-c/web/member/song` | 获取音频条目的创作成员。 |
| `lyric` | GET | `https://www.bilibili.com/audio/music-service-c/web/song/lyric` | 获取音频条目的歌词正文。 |
| `status_number` | GET | `https://www.bilibili.com/audio/music-service-c/web/stat/song` | 获取音频条目的状态计数。 |
| `collection_status` | GET | `https://www.bilibili.com/audio/music-service-c/web/collections/songs-coll` | 获取当前账号是否已收藏某个音频条目。 |
| `coin_count` | GET | `https://www.bilibili.com/audio/music-service-c/web/coin/audio` | 获取当前账号对某个音频条目的投币数量。 |
| `stream_url_web` | GET | `https://www.bilibili.com/audio/music-service-c/web/url` | 获取 Web 音频流 URL payload。 |
| `stream_url` | GET | `https://api.bilibili.com/audio/music-service-c/url` | 获取 app 风格的音频流 URL payload。 |
| `collections_list` | GET | `https://www.bilibili.com/audio/music-service-c/web/collections/list` | 获取当前账号创建的音频收藏夹。 |
| `collection_info` | GET | `https://www.bilibili.com/audio/music-service-c/web/collections/info` | 获取音频收藏夹信息。 |
| `hot_menu` | GET | `https://www.bilibili.com/audio/music-service-c/web/menu/hit` | 获取热门音频收藏夹。 |
| `rank_menu` | GET | `https://www.bilibili.com/audio/music-service-c/web/menu/rank` | 获取音频榜单菜单。 |
| `rank_period` | GET | `https://api.bilibili.com/x/copyright-music-publicity/toplist/all_period` | 获取音频榜单可用期数。 |
| `rank_detail` | GET | `https://api.bilibili.com/x/copyright-music-publicity/toplist/detail` | 获取单个音频榜单期数详情。 |
| `rank_music_list` | GET | `https://api.bilibili.com/x/copyright-music-publicity/toplist/music_list` | 获取单个音频榜单期数的音乐条目。 |
| `subscribe_rank` | POST | `https://api.bilibili.com/x/copyright-music-publicity/toplist/subscribe/update` | 订阅或取消订阅音频榜单。 |
| `space_audio` | GET | `https://www.bilibili.com/audio/music-service/web/song/upper` | 获取用户空间中的音频投稿列表。 |

## message

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `unread_count` | GET | `https://api.vc.bilibili.com/x/im/web/msgfeed/unread` | 获取未读消息计数。 |
| `reply_feed` | GET | `https://api.bilibili.com/x/msgfeed/reply` | 获取回复通知流条目。 |
| `single_unread` | GET | `https://api.vc.bilibili.com/session_svr/v1/session_svr/single_unread` | 获取未读私信计数。 |
| `feed_unread` | GET | `https://api.bilibili.com/x/msgfeed/unread` | 获取消息中心各分类未读数。 |
| `at_feed` | GET | `https://api.bilibili.com/x/msgfeed/at` | 获取 @ 我的消息列表。 |
| `like_feed` | GET | `https://api.bilibili.com/x/msgfeed/like` | 获取收到的赞消息列表。 |
| `delete_feed_item` | POST | `https://api.bilibili.com/x/msgfeed/del` | 删除消息中心的单条消息。 |
| `sys_notify_list` | GET | `https://message.bilibili.com/x/sys-msg/query_notify_list` | 获取系统通知列表。 |
| `sys_notify_mark_read` | GET | `https://message.bilibili.com/x/sys-msg/update_cursor` | 将系统通知标记为已读。 |
| `like_detail` | GET | `https://api.bilibili.com/x/msgfeed/like_detail` | 获取单条点赞消息的点赞人列表。 |
| `set_feed_notice` | POST | `https://api.bilibili.com/x/msgfeed/notice` | 设置单条消息的通知状态（开启或关闭）。 |
| `delete_sys_notify` | POST | `https://message.bilibili.com/x/sys-msg/del_notify_list` | 删除系统通知。 |
| `send` | POST | `https://api.vc.bilibili.com/web_im/v1/web_im/send_msg` | 发送私信（mutating），需要 Cookie、CSRF 和 WBI；不会自动重试。 |
| `sessions` | GET | `https://api.vc.bilibili.com/session_svr/v1/session_svr/get_sessions` | 获取一页全部会话（private-read），不会确认已读。 |
| `session_messages` | GET | `https://api.vc.bilibili.com/svr_sync/v1/svr_sync/fetch_session_msgs` | 获取一页用户私信（private-read），保持服务端顺序，不自动翻页或标记已读。 |
| `remove_session` | POST | `https://api.vc.bilibili.com/session_svr/v1/session_svr/remove_session` | 删除会话（WBI 签名表单）。 |
| `set_session_top` | POST | `https://api.vc.bilibili.com/session_svr/v1/session_svr/set_top` | 置顶或取消置顶会话（WBI 签名表单）。 |
| `ack_session` | GET | `https://api.vc.bilibili.com/session_svr/v1/session_svr/update_ack` | 将会话消息标记为已读（WBI 签名 query）。 |
| `session_ss` | GET | `https://api.vc.bilibili.com/link_setting/v1/link_setting/get_session_ss` | 查询会话推送与关注设置。 |
| `set_session_push` | POST | `https://api.vc.bilibili.com/link_setting/v1/link_setting/set_push_ss` | 设置会话推送开关。 |
| `msg_dnd` | GET | `https://api.vc.bilibili.com/link_setting/v1/link_setting/get_msg_dnd` | 查询与某用户的免打扰设置。 |
| `set_msg_dnd` | POST | `https://api.vc.bilibili.com/link_setting/v1/link_setting/set_msg_dnd` | 设置与某用户的免打扰开关。 |
| `report_im` | POST | `https://api.vc.bilibili.com/x/bplus/im/report/add` | 举报私信消息。 |

## misc

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `buvid3` | GET | `https://api.bilibili.com/x/web-frontend/getbuvid` | 获取 Web buvid3 值。 |
| `buvid` | GET | `https://api.bilibili.com/x/frontend/finger/spi` | 获取 Web buvid3 和 buvid4 值。 |
| `b23_short_link` | POST | `https://api.biliapi.net/x/share/click` | 生成 b23.tv 短链接。 |
| `bili_ticket` | POST | `https://api.bilibili.com/bapis/bilibili.api.ticket.v1.Ticket/GenWebTicket` | 生成 bili_ticket payload。 |
| `bili_ticket_string` | GET | `-` | 生成 bili_ticket，并只返回 ticket 字符串。 |
| `emote_all_packages` | GET | `https://api.bilibili.com/x/emote/setting/panel` | 获取全部可用表情包列表。 |
| `emote_my_packages` | GET | `https://api.bilibili.com/x/emote/user/panel/web` | 获取当前账号的表情列表。 |
| `emote_package` | GET | `https://api.bilibili.com/x/emote/package` | 获取指定表情包的明细。 |
| `emote_package_add` | POST | `https://api.bilibili.com/x/emote/package/add` | 添加表情包，只能添加有会员权限或已购买的表情包。 |
| `emote_package_remove` | POST | `https://api.bilibili.com/x/emote/package/remove` | 移除表情包。 |
| `activate_buvid` | POST | `https://api.bilibili.com/x/internal/gaia-gateway/ExClimbWuzhi` | 激活 buvid3 风控指纹。 |
| `gaia_vgate_register` | POST | `https://api.bilibili.com/x/gaia-vgate/v1/register` | 注册风控验证会话，返回极验 gt / challenge / token。 |
| `gaia_vgate_validate` | POST | `https://api.bilibili.com/x/gaia-vgate/v1/validate` | 提交极验结果完成风控校验，通过后原请求可重放。 |
| `dynamic_entrance` | GET | `https://api.bilibili.com/x/web-interface/dynamic/entrance` | 获取首页动态入口的未读提示。 |
| `bgm_detail` | GET | `https://api.bilibili.com/x/copyright-music-publicity/bgm/detail` | 获取视频 BGM 详情（WBI 签名）。 |
| `bgm_recommend` | GET | `https://api.bilibili.com/x/copyright-music-publicity/bgm/recommend_list` | 获取 BGM 相关推荐。 |
| `bgm_wish_update` | POST | `https://api.bilibili.com/x/copyright-music-publicity/bgm/wish/update` | 收藏或取消收藏 BGM（想听）。 |
| `match_info` | GET | `https://api.bilibili.com/x/esports/match/info` | 获取电竞赛事信息。 |
| `server_time` | GET | `https://api.bilibili.com/x/click-interface/click/now` | 取 B 站服务器当前时间（秒级时间戳）。 |
| `space_shop` | POST | `https://mall.bilibili.com/community-hub/small_shop/feed/tab/item` | 获取用户空间中的会员购小店商品列表。 |
| `zone` | GET | `https://api.bilibili.com/x/web-interface/zone` | 查询当前 IP 的地理位置（主站接口）。 |
| `live_ip_info` | GET | `https://api.live.bilibili.com/xlive/web-room/v1/index/getIpInfo` | 查询当前 IP 的地理位置（直播接口）。 |
| `broadcast_servers` | GET | `https://api.bilibili.com/x/web-interface/broadcast/servers` | 查询全站广播推送服务器列表。 |

## electric

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `bcoin_quick_pay` | POST | `https://api.bilibili.com/x/ugcpay/web/v2/trade/elec/pay/quick` | 执行 B 币快速充电并返回标准 payload 结果。 |
| `send_message` | POST | `https://api.bilibili.com/x/ugcpay/trade/elec/message` | 发送充电留言并返回标准 payload 结果。 |
| `reply_remark` | POST | `https://member.bilibili.com/x/web/elec/remark/reply` | 回复充电留言并返回标准 payload 结果。 |
| `month_up_list` | GET | `https://api.bilibili.com/x/ugcpay-rank/elec/month/up` | 获取 UP 用户的月度公开充电列表。 |
| `video_show` | GET | `https://api.bilibili.com/x/web-interface/elec/show` | 获取视频充电鸣谢。 |
| `recharge_list` | GET | `https://pay.bilibili.com/bk/brokerage/listForCustomerRechargeRecord` | 获取已认证账号收到的充电记录。 |
| `rank_recent` | GET | `https://member.bilibili.com/x/h5/elec/rank/recent` | 获取近期充电排行历史。 |
| `charge_record` | GET | `https://api.live.bilibili.com/xlive/revenue/v1/guard/getChargeRecord` | 获取已认证账号的月度充电记录。 |
| `upower_item_detail` | GET | `https://api.bilibili.com/x/upower/item/detail` | 获取 UP 用户的月度充电项目详情。 |
| `charge_follow_info` | GET | `https://api.bilibili.com/x/upower/charge/follow/info` | 获取已认证账号与 UP 用户的月度充电关系。 |
| `upower_member_rank` | GET | `https://api.bilibili.com/x/upower/up/member/rank/v2` | 获取 UP 用户的月度充电成员排行。 |
| `remark_list` | GET | `https://member.bilibili.com/x/web/elec/remark/list` | 列出已认证账号收到的充电留言。 |
| `remark_detail` | GET | `https://member.bilibili.com/x/web/elec/remark/detail` | 按 id 获取一条充电留言。 |
| `legacy_quick_pay` | POST | `https://api.bilibili.com/x/ugcpay/trade/elec/pay/quick` | 使用老版接口以 B 币快速充电。 |
| `create_qr_code` | POST | `https://api.bilibili.com/x/ugcpay/web/v2/trade/elec/pay/qr_code/create` | 申请充电二维码与扫码秘钥（微信/支付宝支付）。 |
| `order_status` | GET | `https://api.bilibili.com/x/ugcpay/trade/elec/pay/order/status` | 轮询扫码支付结果。 |

## opus

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `space_feed` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/opus/feed/space` | 获取用户空间 feed 中的 opus 条目。 |
| `detail` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/opus/detail` | 获取图文详情。 |
| `fav_feed` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/opus/feed/fav` | 获取当前账号收藏的专栏与图文。 |
| `topic_detail` | GET | `https://api.bilibili.com/x/topic/web/details/top` | 获取话题顶部详情。 |
| `topic_feed` | GET | `https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/topic` | 获取话题动态流。 |
| `fav_topics` | GET | `https://api.bilibili.com/x/topic/web/fav/list` | 获取收藏的话题列表。 |
| `add_fav_topic` | POST | `https://api.bilibili.com/x/topic/fav/sub/add` | 收藏话题。 |
| `cancel_fav_topic` | POST | `https://api.bilibili.com/x/topic/fav/sub/cancel` | 取消收藏话题。 |
| `like_topic` | POST | `https://api.bilibili.com/x/topic/like` | 点赞或取消点赞话题。 |
| `upload_image` | POST | `https://api.bilibili.com/x/upload/web/image` | 上传图片，返回可用于动态或图文的图片地址。 |

## note

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `add` | POST | `https://api.bilibili.com/x/note/add` | 保存视频笔记并返回标准 payload 结果。 |
| `delete` | POST | `https://api.bilibili.com/x/note/del` | 删除视频笔记并返回标准 payload 结果。 |
| `is_forbid` | GET | `https://api.bilibili.com/x/note/is_forbid` | 检查稿件是否禁止笔记。 |
| `private_info` | GET | `https://api.bilibili.com/x/note/info` | 获取私有笔记内容。 |
| `public_info` | GET | `https://api.bilibili.com/x/note/publish/info` | 获取公开笔记内容。 |
| `archive_list` | GET | `https://api.bilibili.com/x/note/list/archive` | 获取稿件的私有笔记 ID。 |
| `user_private_list` | GET | `https://api.bilibili.com/x/note/list` | 获取当前用户拥有的私有笔记。 |
| `public_archive_list` | GET | `https://api.bilibili.com/x/note/publish/list/archive` | 获取稿件的公开笔记。 |
| `user_public_list` | GET | `https://api.bilibili.com/x/note/publish/list/user` | 获取某个用户创作的公开笔记。 |

## manga

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `manga_share_comic` | POST | `https://manga.bilibili.com/twirp/activity.v1.Activity/ShareComic` | 分享漫画获取积分 |
| `season_info` | POST | `https://manga.bilibili.com/twirp/user.v1.Season/GetSeasonInfo` | 获取漫画 season 信息。 |
| `clock_in_info` | POST | `https://manga.bilibili.com/twirp/activity.v1.Activity/GetClockInInfo` | 获取漫画签到状态信息。 |
| `user_point` | POST | `https://manga.bilibili.com/twirp/pointshop.v1.Pointshop/GetUserPoint` | 获取当前漫画积分余额。 |
| `point_products` | POST | `https://manga.bilibili.com/twirp/pointshop.v1.Pointshop/ListProduct` | 列出漫画积分商城商品。 |
| `coupons` | POST | `https://manga.bilibili.com/twirp/user.v1.User/GetCoupons` | 获取当前账号的漫画券。 |
| `manga_clock_in` | POST | `https://manga.bilibili.com/twirp/activity.v1.Activity/ClockIn` | 漫画签到 |
| `manga_clock_in_makeup` | POST | `https://manga.bilibili.com/twirp/activity.v1.Activity/ClockIn?platform=android` | 漫画补签 |
| `manga_buy_episode` | POST | `https://manga.bilibili.com/twirp/comic.v1.Comic/BuyEpisode?platform=web` | 购买漫画章节 |
| `manga_buy_episode_with_coupon` | - | `-` | 使用漫读券购买漫画章节 |
| `manga_buy_episode_with_free` | - | `-` | 使用新人等免购买漫画章节 |
| `manga_buy_episode_with_general_coupon` | - | `-` | 使用通用券购买漫画章节 |
| `manga_point_exchange` | POST | `https://manga.bilibili.com/twirp/pointshop.v1.Pointshop/Exchange` | 兑换物品 |

## activity

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `info` | GET | `https://api.bilibili.com/x/activity/subject/info` | 获取活动主题信息。 |
| `list` | GET | `https://api.bilibili.com/x/activity/page/list` | 获取活动列表。 |
| `list_default` | GET | `-` | 使用 Bilibili Web 默认值获取活动列表。 |

## clientinfo

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `ip` | GET | `https://api.live.bilibili.com/ip_service/v1/ip_service/get_ip_addr` | 查询 IP 地理位置信息。 |

## vip

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `receive_privilege` | POST | `https://api.bilibili.com/x/vip/privilege/receive` | 领取 VIP 特权券并返回标准 payload 结果。 |
| `add_experience` | POST | `https://api.bilibili.com/x/vip/experience/add` | 增加每日 VIP 经验并返回标准 payload 结果。 |
| `center_info` | GET | `https://api.bilibili.com/x/vip/web/vip_center/combine` | 获取 VIP 中心信息。 |

## wallet

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `info` | POST | `https://pay.bilibili.com/paywallet/wallet/getUserWallet` | 获取已认证钱包信息。 |

## web_widget

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `region_banner` | GET | `https://api.bilibili.com/x/web-show/region/banner` | 获取分区轮播 banner 数据。 |
| `header_page` | GET | `https://api.bilibili.com/x/web-show/page/header` | 获取首页头图数据。 |
| `online` | GET | `https://api.bilibili.com/x/web-interface/online` | 获取当前按分区统计的在线投稿数。 |

## creativecenter

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `season_list` | GET | `https://member.bilibili.com/x2/creative/web/seasons` | 列出当前已认证用户创建的合集。 |
| `season_info` | GET | `https://member.bilibili.com/x2/creative/web/season` | 按 season id 获取一个创作中心合集。 |
| `season_by_aid` | GET | `https://member.bilibili.com/x2/creative/web/season/aid` | 获取包含指定 archive id 的合集。 |
| `season_section_episodes` | GET | `https://member.bilibili.com/x2/creative/web/season/section` | 获取创作中心合集分区中的视频。 |
| `archives_list` | GET | `https://member.bilibili.com/x2/creative/web/archives/sp` | 列出当前已认证创作者的稿件。 |
| `archive_videos` | GET | `https://member.bilibili.com/x/web/archive/videos` | 获取创作者稿件的基础视频信息。 |
| `up_stat` | GET | `https://member.bilibili.com/x/web/index/stat` | 获取创作者视频统计。 |
| `archive_compare` | GET | `https://member.bilibili.com/x/web/data/archive_diagnose/compare` | 获取创作者稿件对比统计。 |
| `article_stat` | GET | `https://member.bilibili.com/x/web/data/article` | 获取创作者专栏统计。 |
| `video_trend` | GET | `https://member.bilibili.com/x/web/data/pandect` | 获取创作者视频趋势数据。 |
| `article_trend` | GET | `https://member.bilibili.com/x/web/data/article/thirty` | 获取创作者专栏趋势数据。 |
| `play_source` | GET | `https://member.bilibili.com/x/web/data/playsource` | 获取创作者播放来源分布。 |
| `viewer_data` | GET | `https://member.bilibili.com/x/web/data/base` | 获取创作者观众分布数据。 |
| `electromagnetic_info` | GET | `https://api.bilibili.com/studio/up-rating/v3/rating/info` | 获取当前账号的电磁力评级信息。 |
| `dynamic_delete` | POST | `https://api.bilibili.com/x/dynamic/feed/operate/remove` | 删除动态 |
| `article_delete` | POST | `https://member.bilibili.com/x/web/article/delete` | 删除专栏 |
| `upload_cover` | POST | `https://member.bilibili.com/x/vu/web/cover/up` | 上传视频封面 |
| `season_create` | POST | `https://member.bilibili.com/x2/creative/web/season/add` | 创建合集 |
| `season_delete` | POST | `https://member.bilibili.com/x2/creative/web/season/del` | 删除合集 |
| `season_episodes_add` | POST | `https://member.bilibili.com/x2/creative/web/season/section/episodes/add` | 添加视频到合集 |
| `season_edit` | POST | `https://member.bilibili.com/x2/creative/web/season/edit` | 编辑合集信息 |
| `season_section_edit` | POST | `https://member.bilibili.com/x2/creative/web/season/section/edit` | 编辑合集小节(需要开启小节功能) |
| `season_section_episode_edit` | POST | `https://member.bilibili.com/x2/creative/web/season/section/episode/edit` | 编辑小节中的章节 |
| `season_enable_section` | POST | `https://member.bilibili.com/x2/creative/web/season/section/switch` | 切换小节/正常显示 |
| `season_section_add_episodes` | POST | `https://member.bilibili.com/x2/creative/web/season/section/episodes/add` | 添加视频到小节(需要开启小节功能) |

## sponsorblock

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `get_skip_segments` | GET | `-` | 获取视频跳过片段（GET /api/skipSegments）。 |
| `get_skip_segments_by_hash` | GET | `-` | 通过 BVID 哈希前缀获取片段（GET /api/skipSegments/:sha256HashPrefix）。 |
| `post_skip_segments` | POST | `-` | 提交跳过片段（POST /api/skipSegments）。 |
| `vote_on_sponsor_time` | POST | `-` | 对片段投票（POST /api/voteOnSponsorTime）。 |
| `viewed_video_sponsor_time` | POST | `-` | 记录跳过片段（POST /api/viewedVideoSponsorTime）。 |
| `segment_info` | GET | `-` | 获取片段详细信息（GET /api/segmentInfo，最多一次查询 10 个）。 |
| `status` | GET | `-` | 检测服务可用性（GET /api/status/:value），返回服务运行时长文本。 |
| `uptime_status` | - | `-` | 检测服务可用性（GET /api/status/uptime）。 |
| `user_info` | GET | `-` | 查询用户统计信息（GET /api/userInfo）。 |
| `get_port_video` | GET | `-` | 查询空降参考（GET /api/portVideo），返回 B 站-YouTube 视频绑定记录。 |
| `post_port_video` | POST | `-` | 提交视频绑定（POST /api/portVideo），返回绑定记录 UUID。 |

## client

| 函数 | 方法 | Endpoint | 用途 |
| --- | --- | --- | --- |
| `ensure_buvid_cookies` | GET | `https://api.bilibili.com/x/frontend/finger/spi` | 确保 cookie jar 已含游客 buvid3/buvid4。 |


---

共 599 个公开方法。