#include "retdec_bridge.h"

#include <exception>
#include <stdexcept>
#include <string>

#include "retdec/common/address.h"
#include "retdec/config/config.h"
#include "retdec/retdec/retdec.h"

namespace retdec_bridge {

struct RetDec::State {
    retdec::config::Config config;
};

RetDec::RetDec(rust::Str input_path, rust::Str support_dir, rust::Str config_path)
    : input_path_(std::string(input_path)),
      support_dir_(std::string(support_dir)),
      config_path_(std::string(config_path)),
      state_(nullptr)
{
}

RetDec::~RetDec() = default;

void RetDec::ensure_initialised()
{
    if (state_) {
        return;
    }
    if (input_path_.empty()) {
        throw std::runtime_error("input path is empty");
    }
    if (config_path_.empty()) {
        throw std::runtime_error("config path is empty");
    }

    auto state = std::make_unique<State>();
    state->config = retdec::config::Config::fromFile(config_path_);

    auto& params = state->config.parameters;
    params.setInputFile(input_path_);
    params.setIsKeepAllFunctions(true);
    params.setIsSelectedDecodeOnly(true);

    if (!support_dir_.empty()) {
        params.setOrdinalNumbersDirectory(support_dir_ + "/ordinals");
        params.libraryTypeInfoPaths.insert(
            support_dir_ + "/generic/types/cstdlib.json");
        params.libraryTypeInfoPaths.insert(
            support_dir_ + "/generic/types/linux.json");
        params.staticSignaturePaths.insert(
            support_dir_ + "/generic/yara_patterns/static-code");
    }

    state_ = std::move(state);
}

rust::String RetDec::decompile_function(std::uint64_t addr)
{
    try {
        ensure_initialised();

        auto& params = state_->config.parameters;
        params.selectedRanges.clear();
        params.selectedFunctions.clear();
        params.selectedRanges.insert(
            retdec::common::AddressRange(addr, addr + 1));

        std::string out;
        retdec::decompile(state_->config, &out);
        if (out.empty()) {
            throw std::runtime_error(
                "no function decoded at the requested address");
        }
        return rust::String(out);
    } catch (const std::exception&) {
        throw;
    } catch (...) {
        throw std::runtime_error("fatal error during decompilation");
    }
}

std::unique_ptr<RetDec> new_decompiler(
    rust::Str input_path,
    rust::Str support_dir,
    rust::Str config_path)
{
    return std::make_unique<RetDec>(input_path, support_dir, config_path);
}

}
