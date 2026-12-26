cmake_minimum_required(VERSION 3.22.1)
project(discord_quest_presence LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(discord_quest_presence SHARED discord_presence.cpp)

set(DISCORD_SOCIAL_SDK_AAR
    "${CMAKE_CURRENT_LIST_DIR}/../../../libs/discord_partner_sdk.aar"
)

if(EXISTS "${DISCORD_SOCIAL_SDK_AAR}")
    find_package(discord_partner_sdk REQUIRED CONFIG)
    target_compile_definitions(discord_quest_presence PRIVATE DQS_WITH_DISCORD_SDK=1)
    target_link_libraries(
        discord_quest_presence
        PRIVATE
        discord_partner_sdk::discord_partner_sdk
    )
else()
    target_compile_definitions(discord_quest_presence PRIVATE DQS_WITH_DISCORD_SDK=0)
endif()

find_library(ANDROID_LOG_LIBRARY log)
target_link_libraries(discord_quest_presence PRIVATE ${ANDROID_LOG_LIBRARY} android)
