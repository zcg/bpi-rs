//! 实测探针：验证 `VideoClient::videoshot` 真实请求是否带着 `index=1`，
//! 以及真实响应里 `index` 字段到底是什么。
//!
//! 联网探针，默认测试路径必须离线，故 `#[ignore]` + `BPI_LIVE_TEST=1` 双重门控。
//! 手动跑：
//! `BPI_LIVE_TEST=1 cargo test --test videoshot_live_probe -- --ignored --nocapture`

use bpi_rs::BpiClient;
use bpi_rs::ids::{Bvid, Cid};
use bpi_rs::video::VideoShotParams;
use bpi_rs::video::params::VideoId;

const BV: &str = "BV1NGZtBwELa";
const CID: u64 = 36085892352;

#[test]
#[ignore = "live API probe; requires explicit BPI_LIVE_TEST review"]
fn probe_live_videoshot_index() {
    if std::env::var("BPI_LIVE_TEST").ok().as_deref() != Some("1") {
        println!("[probe] BPI_LIVE_TEST 未开启，跳过");
        return;
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");

    rt.block_on(async {
        let client = BpiClient::new().expect("client");
        if let Err(e) = client.ensure_buvid_cookies().await {
            println!("[probe] ensure_buvid_cookies 失败（不影响观测）: {e}");
        }

        // ── 1. 原始响应：直接看 index 字段 ──
        let raw = client
            .get("https://api.bilibili.com/x/player/videoshot")
            .query(&[
                ("bvid", BV.to_string()),
                ("cid", CID.to_string()),
                ("index", "1".to_string()),
            ])
            .send()
            .await
            .expect("raw send")
            .text()
            .await
            .expect("raw text");
        println!("[probe] 原始响应长度 = {} 字节", raw.len());
        match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(v) => {
                let data = &v["data"];
                let idx = &data["index"];
                println!(
                    "[probe] code={} index.kind={} index.len={}",
                    v["code"],
                    match idx {
                        serde_json::Value::Array(a) => format!("Array({})", a.len()),
                        other => format!("{other}"),
                    },
                    idx.as_array().map(|a| a.len()).unwrap_or(usize::MAX),
                );
                if let Some(a) = idx.as_array() {
                    println!("[probe] index 前 8 项 = {:?}", &a[..a.len().min(8)]);
                }
                println!(
                    "[probe] data.keys = {:?}",
                    data.as_object()
                        .map(|o| o.keys().cloned().collect::<Vec<_>>())
                        .unwrap_or_default()
                );
                println!(
                    "[probe] img_x_len={} img_y_len={} image.len={}",
                    data["img_x_len"],
                    data["img_y_len"],
                    data["image"].as_array().map(|a| a.len()).unwrap_or(0)
                );
                println!("[probe] raw 前 160 字符 = {}", &raw[..raw.len().min(160)]);
            }
            Err(e) => println!("[probe] 原始响应 JSON 解析失败: {e}"),
        }

        // ── 2. 走库函数（与 bili-rs 完全相同调用）──
        let with_index = client
            .video()
            .videoshot(
                VideoShotParams::new(VideoId::Bvid(BV.parse::<Bvid>().expect("bvid")))
                    .cid(Cid::new(CID).expect("cid"))
                    .with_index(true),
            )
            .await
            .expect("videoshot(with_index=true)");
        println!(
            "[probe] with_index=true  → image={} index={} first={:?}",
            with_index.image.len(),
            with_index.index.len(),
            with_index.index.first()
        );

        let without = client
            .video()
            .videoshot(
                VideoShotParams::new(VideoId::Bvid(BV.parse::<Bvid>().expect("bvid")))
                    .cid(Cid::new(CID).expect("cid")),
            )
            .await
            .expect("videoshot(with_index=false)");
        println!(
            "[probe] with_index=false → image={} index={}",
            without.image.len(),
            without.index.len()
        );
    });
}
