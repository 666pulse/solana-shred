use solana_entry::entry::Entry;
use std::fs::File;
use std::io::{BufReader, Read};

/// 假定输入文件为一组连续 entries 二进制表示，见 solana-entry 定义
pub fn decode_file(path: &str) -> Result<(), String> {
    let f = File::open(path).map_err(|e| format!("无法打开文件：{e}"))?;
    let mut rdr = BufReader::new(f);
    let mut buffer = Vec::new();
    rdr.read_to_end(&mut buffer)
        .map_err(|e| format!("读取文件失败：{e}"))?;

    // 假设文件是一批 Entry Vec<u8> 用 bincode 编码
    match bincode::deserialize::<Vec<Entry>>(&buffer) {
        Ok(entries) => {
            let tx_count: usize = entries.iter().map(|e| e.transactions.len()).sum();
            println!("解析结果：");
            println!("Entry 数量：{}", entries.len());
            println!("交易总数：{}", tx_count);
            for (i, entry) in entries.iter().enumerate() {
                println!(
                    "Entry #{}, Hash: {}, 交易数：{}",
                    i,
                    entry.hash,
                    entry.transactions.len()
                );
            }
            Ok(())
        }
        Err(e) => Err(format!("bincode 反序列化失败：{e}")),
    }
}
