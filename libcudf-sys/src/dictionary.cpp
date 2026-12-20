#include "dictionary.h"
#include "libcudf-sys/src/lib.rs.h"

#include <cudf/column/column.hpp>
#include <cudf/dictionary/dictionary_column_view.hpp>
#include <cudf/dictionary/encode.hpp>
#include <cudf/replace.hpp>
#include <cudf/scalar/scalar.hpp>

#include <stdexcept>

namespace libcudf_bridge {
    std::unique_ptr<DictionaryParts> dictionary_encode(
        const ColumnView& input,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        if (!input.inner) {
            throw std::invalid_argument("Cannot use a null column view");
        }
        auto dict = cudf::dictionary::encode(
            *input.inner, cudf::data_type{cudf::type_id::INT32}, stream.inner, mr.inner);
        cudf::dictionary_column_view view(dict->view());
        auto parts = std::make_unique<DictionaryParts>();
        parts->keys = std::make_unique<cudf::column>(view.keys(), stream.inner, mr.inner);
        // NULL rows point one past the last key.
        cudf::numeric_scalar<int32_t> past_end(
            static_cast<int32_t>(view.keys_size()), true, stream.inner);
        parts->indices = cudf::replace_nulls(
            view.get_indices_annotated(), past_end, stream.inner, mr.inner);
        // `past_end` lives on the host side of this frame; finish before it goes away.
        stream.inner.synchronize();
        return parts;
    }

    std::unique_ptr<Column> dictionary_take_keys(DictionaryParts& parts) {
        if (!parts.keys) {
            throw std::logic_error("dictionary keys already taken");
        }
        return std::make_unique<Column>(column_from_unique_ptr(std::move(parts.keys)));
    }

    std::unique_ptr<Column> dictionary_take_indices(DictionaryParts& parts) {
        if (!parts.indices) {
            throw std::logic_error("dictionary indices already taken");
        }
        return std::make_unique<Column>(column_from_unique_ptr(std::move(parts.indices)));
    }
} // namespace libcudf_bridge
