#include "selection.h"
#include "libcudf-sys/src/lib.rs.h"

#include <cudf/column/column.hpp>
#include <cudf/copying.hpp>

#include <stdexcept>

namespace libcudf_bridge {
    std::unique_ptr<Column> copy_if_else(
        const ColumnView& lhs,
        const ColumnView& rhs,
        const ColumnView& mask,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        if (!lhs.inner || !rhs.inner || !mask.inner) {
            throw std::invalid_argument("Cannot use a null column view");
        }
        auto result = cudf::copy_if_else(*lhs.inner, *rhs.inner, *mask.inner, stream.inner, mr.inner);
        return std::make_unique<Column>(column_from_unique_ptr(std::move(result)));
    }
} // namespace libcudf_bridge
