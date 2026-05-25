#pragma once

#include <cstdint>
#include <memory>
#include <string>

#include "rust/cxx.h"

namespace retdec_bridge {

class RetDec {
public:
    RetDec(rust::Str input_path, rust::Str support_dir, rust::Str config_path);
    ~RetDec();

    RetDec(const RetDec&) = delete;
    RetDec& operator=(const RetDec&) = delete;
    RetDec(RetDec&&) = delete;
    RetDec& operator=(RetDec&&) = delete;

    rust::String decompile_function(std::uint64_t addr);

private:
    struct State;

    void ensure_initialised();

    std::string input_path_;
    std::string support_dir_;
    std::string config_path_;
    std::unique_ptr<State> state_;
};

std::unique_ptr<RetDec> new_decompiler(
    rust::Str input_path,
    rust::Str support_dir,
    rust::Str config_path);

}
