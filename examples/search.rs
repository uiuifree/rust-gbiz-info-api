//! 法人検索と詳細情報取得のサンプル。
//!
//! ```sh
//! API_TOKEN=YOUR_API_TOKEN cargo run --example search
//! ```

use gbiz_info_api::{GbizInfoClient, HojinSearchQuery};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("API_TOKEN").expect("環境変数 API_TOKEN を設定してください");
    let client = GbizInfoClient::new(token);

    // 愛知県の株式会社を「トヨタ自動車」で検索
    let query = HojinSearchQuery::new()
        .name("トヨタ自動車")
        .corporate_type("301")
        .prefecture("23")
        .limit(5);
    let res = client.search(&query).await?;
    for info in res.into_hojin_infos() {
        println!(
            "{} {}",
            info.corporate_number.as_deref().unwrap_or("-"),
            info.name.as_deref().unwrap_or("-"),
        );
    }

    // 法人番号を指定して財務情報を取得
    let res = client.finance("1180301018771").await?;
    for info in res.into_hojin_infos() {
        let Some(finance) = info.finance else {
            continue;
        };
        for index in finance.management_index.unwrap_or_default() {
            println!(
                "第{}期 売上高: {} {}",
                index.period.as_deref().unwrap_or("-"),
                index.net_sales_summary_of_business_results.unwrap_or(0),
                index
                    .net_sales_summary_of_business_results_unit_ref
                    .as_deref()
                    .unwrap_or(""),
            );
        }
    }
    Ok(())
}
