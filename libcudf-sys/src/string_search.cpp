#include "string_search.h"
#include "libcudf-sys/src/lib.rs.h"

#include <cudf/column/column.hpp>
#include <cudf/strings/contains.hpp>
#include <cudf/strings/regex/regex_program.hpp>
#include <cudf/strings/replace_re.hpp>
#include <cudf/strings/strings_column_view.hpp>

#include <stdexcept>
#include <string>

namespace libcudf_bridge {
    std::unique_ptr<Column> strings_like(
        const ColumnView& input,
        const rust::Str pattern,
        const rust::Str escape,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        if (!input.inner) {
            throw std::invalid_argument("Cannot use a null column view");
        }
        if (input.inner->type().id() != cudf::type_id::STRING) {
            throw std::invalid_argument("Expected a strings column");
        }
        // cuDF keeps views of these until the stream is synchronized: own them here and
        // synchronize below, before they go away.
        const std::string pattern_copy(pattern.data(), pattern.size());
        const std::string escape_copy(escape.data(), escape.size());
        auto result = cudf::strings::like(
            cudf::strings_column_view(*input.inner),
            pattern_copy,
            escape_copy,
            stream.inner,
            mr.inner);
        stream.inner.synchronize();
        return std::make_unique<Column>(column_from_unique_ptr(std::move(result)));
    }

    std::unique_ptr<Column> strings_replace_with_backrefs(
        const ColumnView& input,
        const rust::Str pattern,
        const rust::Str replacement,
        const CudaStreamView& stream,
        const DeviceAsyncResourceRef& mr) {
        if (!input.inner) {
            throw std::invalid_argument("Cannot use a null column view");
        }
        if (input.inner->type().id() != cudf::type_id::STRING) {
            throw std::invalid_argument("Expected a strings column");
        }
        const std::string pattern_copy(pattern.data(), pattern.size());
        const std::string replacement_copy(replacement.data(), replacement.size());
        auto program = cudf::strings::regex_program::create(pattern_copy);
        auto result = cudf::strings::replace_with_backrefs(
            cudf::strings_column_view(*input.inner),
            *program,
            replacement_copy,
            stream.inner,
            mr.inner);
        // The program and the replacement must outlive the GPU work.
        stream.inner.synchronize();
        return std::make_unique<Column>(column_from_unique_ptr(std::move(result)));
    }
} // namespace libcudf_bridge
