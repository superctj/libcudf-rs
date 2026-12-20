//! Row hashing.

use crate::device_resource::resource_ref;
use crate::stream::stream_ref;
use crate::{CuDFColumn, CuDFError, CuDFTableView};
use libcudf_sys::ffi;

/// MurmurHash3 (32-bit) of each row of `table` (all its columns together), as a UInt32
/// column. Equal rows get equal hashes, so the hash can split rows into partitions where
/// equal keys always land together. NULLs hash to a fixed value.
pub fn murmurhash3_x86_32(table: &CuDFTableView, seed: u32) -> Result<CuDFColumn, CuDFError> {
    let execution_stream = table.execution_stream();
    // SAFETY: `execution_stream` outlives `stream`, which is used only during this call.
    let stream = unsafe { execution_stream.view()? };
    let mr = ffi::get_current_device_resource_ref();
    let inner = ffi::murmurhash3_x86_32(
        table.inner(),
        seed,
        stream_ref(&stream)?,
        resource_ref(&mr)?,
    )?;
    CuDFColumn::try_from_inner_on_stream(inner, execution_stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CuDFTable;
    use arrow::array::*;

    #[test]
    fn equal_rows_hash_equal() -> Result<(), Box<dyn std::error::Error>> {
        let batch = record_batch!(
            (
                "s",
                Utf8,
                [Some("a"), Some("b"), Some("a"), None, None, Some("")]
            ),
            ("k", Int32, [Some(1), Some(1), Some(1), None, None, Some(1)])
        )?;
        let view = CuDFTable::try_from_arrow_host(batch)?.into_view();
        let hashes = murmurhash3_x86_32(&view, 0)?;
        let result = std::sync::Arc::new(hashes).view().to_arrow_host()?;
        let hashes = result
            .as_any()
            .downcast_ref::<UInt32Array>()
            .expect("murmurhash3_x86_32 gives UInt32");
        assert_eq!(hashes.len(), 6);
        assert_eq!(hashes.value(0), hashes.value(2), "equal rows");
        assert_eq!(hashes.value(3), hashes.value(4), "NULL rows");
        assert_ne!(hashes.value(0), hashes.value(1));
        assert_ne!(hashes.value(5), hashes.value(3), "'' is not NULL");
        assert_eq!(hashes.null_count(), 0);
        Ok(())
    }
}
