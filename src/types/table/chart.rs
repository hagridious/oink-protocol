//! Table 的**图表视图配置**（`table.data.chart`，规格 `docs/features/31-table-chart-view.md`）。
//!
//! 图表不是独立 kind：它只是 Table 卡的一种视图。这里只放**纯数据**（无 DOM / 无 leptos），
//! 渲染与布局在 `crate::chart`。
//!
//! **可扩展**：公共字段在顶层（`visible/type/decimals`），每种图表自己的规则放
//! `options.<type>`（例如 `options.pie.valueCol`、未来的 `options.column.stacked`）。
//! 未知顶层键进 `extra`、未知 options 原样保留，旧代码/新代码不会互相写丢配置。

use serde_json::{Map, Value, json};

/// 图表类型。未知值读取时回落柱状图（Column）。
///
/// **垂直柱统一叫 Column**；v0.2.2 开发中，数据键只有规范名
/// `column` / `stackedColumn`，不保留旧名兼容。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartType {
    #[default]
    Column,
    /// 堆叠柱（垂直柱，Stacked Column）。
    StackedColumn,
    Line,
    /// 面积图（折线 + 线下填充）。
    Area,
    Pie,
}

impl ChartType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Column => "column",
            Self::StackedColumn => "stackedColumn",
            Self::Line => "line",
            Self::Area => "area",
            Self::Pie => "pie",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "column" => Some(Self::Column),
            "stackedColumn" => Some(Self::StackedColumn),
            "line" => Some(Self::Line),
            "area" => Some(Self::Area),
            "pie" => Some(Self::Pie),
            _ => None,
        }
    }
}

/// 轴/标签的小数位档位。`Auto` / `Two` = 最多 2 位（去掉尾随 0）；
/// `Zero` / `One` = 固定 0 / 1 位（只为历史数据保留）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Decimals {
    #[default]
    Auto,
    Zero,
    One,
    Two,
}

impl Decimals {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Zero => "0",
            Self::One => "1",
            Self::Two => "2",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "auto" => Some(Self::Auto),
            "0" => Some(Self::Zero),
            "1" => Some(Self::One),
            "2" => Some(Self::Two),
            _ => None,
        }
    }

    /// 最多几位小数；`Auto` / `Two` 都给上限 2（超过两位就四舍五入）。
    pub fn max_places(self) -> usize {
        match self {
            Self::Auto | Self::Two => 2,
            Self::One => 1,
            Self::Zero => 0,
        }
    }

    /// 是否固定小数位（`Auto` / `Two` 去掉尾随 0）。
    pub fn fixed(self) -> bool {
        matches!(self, Self::Zero | Self::One)
    }
}

/// 图表数字显示的固定规则：**最多 2 位小数**（有小数才显示，去掉尾随 0）。
///
/// 面板不再提供小数位选择；`ChartView::decimals` 保留为历史字段，
/// 仍随数据读写，但渲染一律用这个常量。
pub const CHART_DECIMALS: Decimals = Decimals::Two;

/// 一张表的图表视图配置。默认 = 表格视图、柱状、最多 2 位小数。
///
/// **首行永远是表头**，不是配置项：Oink 的 Table 就是这种表；图表不再提供
/// "First row is header" 开关。旧的 `headerRow` 键读入时丢弃（v0.2.2 未发布，无兼容负担）。
#[derive(Clone, Debug, PartialEq)]
pub struct ChartView {
    pub visible: bool,
    pub chart_type: ChartType,
    /// 历史显示字段：仍随数据读写，渲染固定使用 [`CHART_DECIMALS`]。
    pub decimals: Decimals,
    /// 按图表类型分组的扩展选项；本版只读 `pie.valueCol`。
    pub options: Map<String, Value>,
    /// 未来顶层字段（未知键原样保留）。
    pub extra: Map<String, Value>,
}

impl Default for ChartView {
    fn default() -> Self {
        Self {
            visible: false,
            chart_type: ChartType::Column,
            decimals: CHART_DECIMALS,
            options: Map::new(),
            extra: Map::new(),
        }
    }
}

impl ChartView {
    /// 缺失 / null / 非对象 → `None`（没有图表配置）。
    pub fn from_value(value: &Value) -> Option<Self> {
        let obj = value.as_object()?;
        let chart_type = obj
            .get("type")
            .and_then(Value::as_str)
            .and_then(ChartType::parse)
            .unwrap_or_default();
        let decimals = obj
            .get("decimals")
            .and_then(Value::as_str)
            .and_then(Decimals::parse)
            .unwrap_or(CHART_DECIMALS);
        let options = obj
            .get("options")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        // `headerRow` 是已退休的键：读入时直接丢掉，不写回、不进 extra。
        let extra = extras(obj, &["visible", "type", "headerRow", "decimals", "options"]);
        Some(Self {
            visible: obj.get("visible").and_then(Value::as_bool).unwrap_or(false),
            chart_type,
            decimals,
            options,
            extra,
        })
    }

    pub fn to_value(&self) -> Value {
        let mut obj = self.extra.clone();
        obj.insert("visible".to_string(), json!(self.visible));
        obj.insert("type".to_string(), json!(self.chart_type.as_str()));
        obj.insert("decimals".to_string(), json!(self.decimals.as_str()));
        if !self.options.is_empty() {
            obj.insert("options".to_string(), Value::Object(self.options.clone()));
        }
        Value::Object(obj)
    }

    /// 饼图用来做权重的列（0 基）。缺省 / 越界 / 非数值列由调用方再兜底。
    pub fn pie_value_col(&self) -> Option<usize> {
        self.options
            .get("pie")
            .and_then(Value::as_object)
            .and_then(|pie| pie.get("valueCol"))
            .and_then(Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
    }

    /// 写饼图 valueCol；`None` 表示回到「第一个数值列」。
    pub fn set_pie_value_col(&mut self, col: Option<usize>) {
        let mut pie = self
            .options
            .get("pie")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        match col {
            Some(col) => {
                pie.insert("valueCol".to_string(), json!(col));
            }
            None => {
                pie.remove("valueCol");
            }
        }
        if pie.is_empty() {
            self.options.remove("pie");
        } else {
            self.options.insert("pie".to_string(), Value::Object(pie));
        }
    }
}

fn extras(obj: &Map<String, Value>, known: &[&str]) -> Map<String, Value> {
    obj.iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_null_is_no_chart() {
        assert!(ChartView::from_value(&Value::Null).is_none());
        assert!(ChartView::from_value(&json!("not-an-object")).is_none());
    }

    #[test]
    fn defaults_are_table_view_bar_and_two_max_decimals() {
        let c = ChartView::from_value(&json!({})).expect("object");
        assert!(!c.visible);
        assert_eq!(c.chart_type, ChartType::Column);
        assert_eq!(c.decimals, CHART_DECIMALS);
    }

    #[test]
    fn retired_header_row_key_is_dropped() {
        let c = ChartView::from_value(&json!({"headerRow": false, "type": "line"})).expect("object");
        let out = c.to_value();
        assert!(out.get("headerRow").is_none());
        assert!(c.extra.get("headerRow").is_none());
    }

    #[test]
    fn unknown_keys_survive_at_both_levels() {
        let src = json!({
            "visible": true,
            "type": "pie",
            "futureTop": { "a": 1 },
            "options": {
                "pie": { "valueCol": 2, "futurePie": true },
                "column": { "stacked": true }
            }
        });
        let c = ChartView::from_value(&src).expect("object");
        assert_eq!(c.pie_value_col(), Some(2));
        let out = c.to_value();
        assert_eq!(out["futureTop"], json!({"a": 1}));
        assert_eq!(out["options"]["pie"]["futurePie"], json!(true));
        assert_eq!(out["options"]["column"]["stacked"], json!(true));
    }

    #[test]
    fn unknown_enum_values_fall_back() {
        let c = ChartView::from_value(&json!({"type": "radar", "decimals": "5"})).expect("object");
        assert_eq!(c.chart_type, ChartType::Column);
        assert_eq!(c.decimals, CHART_DECIMALS);
    }

    #[test]
    fn column_and_area_round_trip() {
        for kind in [ChartType::Column, ChartType::StackedColumn, ChartType::Area] {
            assert_eq!(ChartType::parse(kind.as_str()), Some(kind));
            let c = ChartView::from_value(&json!({"visible": true, "type": kind.as_str()})).expect("object");
            assert_eq!(c.chart_type, kind);
            assert_eq!(c.to_value()["type"], json!(kind.as_str()));
        }
    }

    #[test]
    fn setting_and_clearing_pie_value_col() {
        let mut c = ChartView::default();
        c.set_pie_value_col(Some(3));
        assert_eq!(c.pie_value_col(), Some(3));
        c.set_pie_value_col(None);
        assert_eq!(c.pie_value_col(), None);
        assert!(c.options.get("pie").is_none());
    }
}
