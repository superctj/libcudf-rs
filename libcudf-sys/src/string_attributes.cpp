#include "string_attributes.h"
#include "libcudf-sys/src/lib.rs.h"

#include <cudf/column/column.hpp>
#include <cudf/strings/attributes.hpp>
#include <cudf/strings/strings_column_view.hpp>

#include <stdexcept>

namespace libcudf_bridge {
    namespace {
        cudf::strings_column_view require_strings(const ColumnView& input) {
            if (!input.inner) {
                throw std::invalid_argument("Cannot use a null column view");
            }
            if (input.inner->type().id() != cudf::type_id::STRING) {
                throw std::invalid_argument("Expected a strings column");
            }
            return cudf::strings_column_view(*input.inner);
        }
    } // namespace

    std::unique_ptr<Column> strings_count_bytes(
        const ColumnView& input,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        auto result = cudf::strings::count_bytes(require_strings(input), stream.inner, mr.inner);
        return std::make_unique<Column>(column_from_unique_ptr(std::move(result)));
    }

    std::unique_ptr<Column> strings_count_characters(
        const ColumnView& input,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        auto result = cudf::strings::count_characters(require_strings(input), stream.inner, mr.inner);
        return std::make_unique<Column>(column_from_unique_ptr(std::move(result)));
    }
} // namespace libcudf_bridge
