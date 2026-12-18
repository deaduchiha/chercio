#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <string_view>
#include <vector>

namespace chercio {
struct Champion { std::string_view en, fa; int protect, dive, range, comfort; };

// Authored practice fixture. No values below are Riot data or measured game performance.
inline constexpr std::array champions{
    Champion{"Jinx", "جینکس", 0, 0, 3, 3}, Champion{"Kai’Sa", "کایسا", 0, 2, 1, 2},
    Champion{"Samira", "سمیرا", 0, 3, 0, 2}, Champion{"Braum", "براوم", 3, 0, 0, 0},
    Champion{"Lulu", "لولو", 3, 0, 1, 0}, Champion{"Vi", "وای", 0, 3, 0, 0},
    Champion{"Leona", "لئونا", 1, 3, 0, 0}, Champion{"Ashe", "اش", 1, 0, 3, 1},
    Champion{"Garen", "گارن", 0, 1, 0, 0}, Champion{"Ahri", "آری", 0, 1, 2, 0},
    Champion{"Caitlyn", "کیتلین", 0, 0, 3, 1}, Champion{"Rakan", "راکان", 2, 3, 0, 0},
    Champion{"Jhin", "جین", 0, 0, 2, 1}, Champion{"Ezreal", "ازریل", 0, 1, 3, 1},
    Champion{"Nautilus", "ناتیلوس", 1, 3, 0, 0}, Champion{"Ornn", "اورن", 2, 1, 0, 0}
};
inline constexpr int empty = -1;
inline constexpr std::size_t team_size = 5;
using Draft = std::array<int, team_size * 2>;
using Bans = std::array<bool, champions.size()>;
inline constexpr Draft fixture{3,4,8,9,empty,5,6,10,11,empty};
inline constexpr std::array candidate_ids{0,1,2,7,10,12,13};

constexpr bool valid(int id) { return id >= 0 && static_cast<std::size_t>(id) < champions.size(); }

inline bool set_pick(Draft& draft, std::size_t slot, int id) {
    if (slot >= draft.size() || (id != empty && !valid(id))) return false;
    if (id != empty) {
        for (std::size_t i = 0; i < draft.size(); ++i)
            if (i != slot && draft[i] == id) return false;
    }
    draft[slot] = id;
    return true;
}

struct Recommendation { int id, score, protection, threat; };

inline std::vector<Recommendation> recommend(const Draft& draft, bool player_is_blue = true, const Bans& bans = {}) {
    int protection = 0, threat = 0;
    for (std::size_t i = 0; i < draft.size(); ++i) {
        const int id = draft[i];
        if (!valid(id)) continue;
        const auto& c = champions[static_cast<std::size_t>(id)];
        if ((i < team_size) == player_is_blue) protection += c.protect;
        else threat += c.dive;
    }
    std::vector<Recommendation> choices;
    for (const int id : candidate_ids) {
        const auto index = static_cast<std::size_t>(id);
        if (bans[index] || std::find(draft.begin(), draft.end(), id) != draft.end()) continue;
        const auto& c = champions[index];
        const int score = c.comfort * 3 + c.range * 2 + (protection * c.range) / 2
                        - threat * (3 - c.range) / 3;
        choices.push_back({id, score, protection, threat});
    }
    std::sort(choices.begin(), choices.end(), [](const auto& a, const auto& b) {
        return a.score == b.score ? a.id < b.id : a.score > b.score;
    });
    if (choices.size() > 3) choices.resize(3);
    return choices;
}
}
