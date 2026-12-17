//! Shared serde helpers; no I/O and no wire types.

use serde::Deserialize;
use serde::Deserializer;

/// `Option<Option<T>>` 补丁字段：缺字段 = 不改，显式 `null` = 清空。
pub(crate) fn double_option<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}
