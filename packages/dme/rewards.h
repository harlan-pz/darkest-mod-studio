/* Steam x64 27064903. The quest instance owns the serialized reward. The
   separate inventory at raid+0x5b0 is a copy and is not used for payout. */
enum {
    raid_quest = 0x52c0,
    town_quests = 0x1230,
    quest_size = 0x2f0,
    completion_items = 0x160,
    inventory_config = 0x20,
    reward_config = 0x5149c64d, /* dme_id("quest_rewards") */
    max_quests = 128
};
typedef struct {
    Byte *items;
    int count;
} Reward;
typedef struct {
    Reward rows[max_quests];
    int n;
} Rewards;

static Reward reward_row(Byte *quest) {
    Reward row = {0};
    if (!region(quest, quest_size, 0))
        return row;
    Byte *system = quest + completion_items;
    if (*(const Byte **)system != client + storage_vtable ||
        *(uint32_t *)(system + inventory_config) != reward_config)
        return row;
    row.items = inventory_slots(system, &row.count);
    return row;
}

/* Keep these views local to the current frame. Never touch the quest
   templates, the shop, or a previous week's board during a transition. */
static Rewards quest_rewards(Byte *raid, Byte *town) {
    Rewards out = {0};
    if (raid) {
        int slots;
        if (region(raid, raid_quest + sizeof(Byte *), 0) && inventory_slots(raid + raid_pack, &slots)) {
            out.rows[0] = reward_row(*(Byte **)(raid + raid_quest));
            out.n = 1;
        }
    } else if (region(town, town_quests + sizeof(Span), 0)) {
        Span list;
        memcpy(&list, town + town_quests, sizeof list);
        size_t size = list.end - list.start;
        if (list.start && size && size <= max_quests * quest_size && !(size % quest_size) &&
            list.end <= list.limit && region((Byte *)list.start, size, 0)) {
            out.n = (int)(size / quest_size);
            for (int i = 0; i < out.n; i++)
                out.rows[i] = reward_row((Byte *)list.start + i * quest_size);
        }
    }
    return out;
}

/* The board isn't necessarily saved again before quitting the game. Derive
   its random stream from the advertised offers, never from their buffs or
   pointers. Once a quest starts the game's own added_buffs take precedence. */
static void roll_rewards(Rewards rewards, int (*roll)(Byte *, int, uint64_t)) {
    uint64_t seed = UINT64_C(0x9e3779b97f4a7c15);
    for (int i = 0; i < rewards.n; i++) {
        Reward row = rewards.rows[i];
        for (int j = 0; j < row.count; j++) {
            Byte *p = row.items + j * item_size;
            if (*(int *)p <= 0 || !memchr(p + item_id, 0, 64))
                continue;
            seed = seed * UINT64_C(1099511628211) + dme_id((char *)p + item_id) + *(int *)p;
        }
    }
    for (int i = 0; i < rewards.n; i++) {
        Reward row = rewards.rows[i];
        for (int j = 0; j < row.count; j++) {
            Byte *item = row.items + j * item_size;
            if (blank_trinket(item))
                roll(item, FROM_QUEST, (seed ^ ((uint64_t)i << 32) ^ ((uint64_t)j << 1)) | 1);
        }
    }
}
