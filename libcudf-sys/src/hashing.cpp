#include "hashing.h"
#include "libcudf-sys/src/lib.rs.h"

#include <cudf/column/column.hpp>
#include <cudf/hashing.hpp>
#include <cudf/table/table_view.hpp>

#include <stdexcept>

namespace libcudf_bridge {
    std::unique_ptr<Column> murmurhash3_x86_32(
        const TableView& input,
        uint32_t seed,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        if (!input.inner) {
            throw std::invalid_argument("Cannot hash a null table view");
        }
        auto hashes = cudf::hashing::murmurhash3_x86_32(*input.inner, seed, stream.inner, mr.inner);
        return std::make_unique<Column>(column_from_unique_ptr(std::move(hashes)));
    }
} // namespace libcudf_bridge
