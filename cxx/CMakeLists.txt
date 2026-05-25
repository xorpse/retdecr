cmake_minimum_required(VERSION 3.13)
project(retdecr_cxx CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

set(RETDEC_ENABLE_ALL OFF CACHE BOOL "" FORCE)
set(RETDEC_TESTS OFF CACHE BOOL "" FORCE)
set(RETDEC_DOC OFF CACHE BOOL "" FORCE)
set(RETDEC_DEV_TOOLS OFF CACHE BOOL "" FORCE)
set(RETDEC_ENABLE_RETDEC ON CACHE BOOL "" FORCE)
set(RETDEC_ENABLE_BIN2LLVMIR ON CACHE BOOL "" FORCE)
set(RETDEC_ENABLE_LLVMIR2HLL ON CACHE BOOL "" FORCE)

add_subdirectory(third-party/retdec)

install(
    FILES third-party/retdec/src/retdec-decompiler/decompiler-config.json
    DESTINATION share/retdec
    RENAME decompiler-config.json
)
