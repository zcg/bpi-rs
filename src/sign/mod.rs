pub mod app;
pub mod bili_ticket;
pub mod wbi;
pub(crate) mod wbi_client;

/// 随机字节的 base64（截断到 max_len）——风控参数 dm_img_str /
/// dm_cover_img_str 用的"设备指纹"随机串（PiliPlus 同款：随机字节 → base64）。
pub fn random_base64(bytes_len: usize) -> String {
    use base64::Engine as _;
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
        ^ (&bytes_len as *const _ as u64);
    let mut bytes = Vec::with_capacity(bytes_len);
    let mut x = seed | 1;
    for _ in 0..bytes_len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        bytes.push((x >> 24) as u8);
    }
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    encoded[..encoded.len().min(bytes_len.max(4))].to_string()
}
