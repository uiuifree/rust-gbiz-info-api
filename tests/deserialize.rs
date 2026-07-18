//! 実 API のレスポンス(フィクスチャ)がデシリアライズできることを検証する。

use gbiz_info_api::{HojinChildResponse, HojinResponse, SearchResponse, UpdateInfoHojinResponse};

#[test]
fn search_response() {
    let json = include_str!("fixtures/search.json");
    let res: SearchResponse = serde_json::from_str(json).expect("デシリアライズ失敗");
    let infos = res.into_hojin_infos();
    assert_eq!(infos.len(), 2);
    let info = &infos[0];
    assert_eq!(info.corporate_number.as_deref(), Some("1000030230012"));
    assert_eq!(info.name.as_deref(), Some("豊田市稲橋財産区"));
    let meta = info.meta_data.as_ref().expect("meta-data がない");
    assert_eq!(meta.source.as_deref(), Some("法人番号公表サイト"));
    assert_eq!(meta.import_frequency.as_deref(), Some("日次"));
}

#[test]
fn hojin_response_with_metadata() {
    let json = include_str!("fixtures/hojin.json");
    let res: HojinResponse = serde_json::from_str(json).expect("デシリアライズ失敗");
    let infos = res.into_hojin_infos();
    assert_eq!(infos.len(), 1);
    let info = &infos[0];
    assert_eq!(info.corporate_number.as_deref(), Some("1180301018771"));
    assert_eq!(info.name.as_deref(), Some("トヨタ自動車株式会社"));
    assert_eq!(info.kind.as_deref(), Some("301"));
    assert!(info.capital_stock.unwrap() > 0);
    assert!(info.employee_number.unwrap() > 0);
    let meta = info.meta_data.as_ref().expect("meta-data がない");
    assert_eq!(meta.key_field.as_deref(), Some("1180301018771"));
    let quality = meta.data_quality.as_ref().expect("data_quality がない");
    assert_eq!(quality.name.as_deref(), Some("政府連携データ"));
}

#[test]
fn finance_response() {
    let json = include_str!("fixtures/finance.json");
    let res: HojinChildResponse = serde_json::from_str(json).expect("デシリアライズ失敗");
    let infos = res.into_hojin_infos();
    assert_eq!(infos.len(), 1);
    let finance = infos[0].finance.as_ref().expect("finance がない");
    let index = finance
        .management_index
        .as_ref()
        .expect("management_index がない");
    assert!(!index.is_empty());
    let first = &index[0];
    assert!(first.net_sales_summary_of_business_results.unwrap() > 0);
    assert_eq!(
        first
            .net_sales_summary_of_business_results_unit_ref
            .as_deref(),
        Some("JPY")
    );
    let shareholders = finance
        .major_shareholders
        .as_ref()
        .expect("major_shareholders がない");
    assert!(shareholders[0].shareholding_ratio.unwrap() > 0.0);
}

#[test]
fn corporation_response() {
    let json = include_str!("fixtures/corporation.json");
    let res: HojinChildResponse = serde_json::from_str(json).expect("デシリアライズ失敗");
    let infos = res.into_hojin_infos();
    let corporations = infos[0]
        .corporation_info
        .as_ref()
        .expect("corporation-info がない");
    assert!(!corporations.is_empty());
    assert!(corporations[0].corporation_name.is_some());
    assert!(corporations[0].insured_number.is_some());
}

#[test]
fn subsidy_response_with_empty_list() {
    let json = include_str!("fixtures/subsidy.json");
    let res: HojinChildResponse = serde_json::from_str(json).expect("デシリアライズ失敗");
    let infos = res.into_hojin_infos();
    assert_eq!(infos[0].subsidy.as_deref(), Some(&[][..]));
}

#[test]
fn update_info_response_with_paging() {
    let json = include_str!("fixtures/update_info.json");
    let res: UpdateInfoHojinResponse = serde_json::from_str(json).expect("デシリアライズ失敗");
    assert_eq!(res.page_number.as_deref(), Some("1"));
    assert_eq!(res.total_count.as_deref(), Some("3649"));
    assert_eq!(res.total_page.as_deref(), Some("37"));
    let infos = res.into_hojin_infos();
    assert_eq!(infos.len(), 2);
    assert!(infos[0].corporate_number.is_some());
}
