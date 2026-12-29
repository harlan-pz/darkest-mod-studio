// Strategy and scripted triggers cannot be inferred from numeric buffs alone.
// Keep the annotations separate from the installed game's actual item data.
export type Bilingual = [string, string];
export const triggers: Record<string, Bilingual> = {
  rw_sunstone_searing: [
    "攻击时自身灼烧2（不可抵抗）",
    "Burn self for 2 on attack (irresistible).",
  ],
  duelist_phantom_wit: [
    "反击击杀自疗25%，反击暴击自疗10%",
    "Riposte kill heals 25%, riposte crit heals 10%.",
  ],
  com_cru_non_euclidean_hilt: [
    "命中附加腐蚀2×2回合（基础120%）",
    "On hit, blight 2 for 2 rounds (120% base).",
  ],
  com_arb_keening_bolts: [
    "攻击时25%概率自身压力+3",
    "25% chance of 3 stress on attack.",
  ],
  com_hel_thirsting_blade: [
    "攻击未命中时自身受5点伤害",
    "Take 5 damage on a miss.",
  ],
  com_coat_many_colours: [
    "击杀时自身精准+2、受到的压力−2%至战斗结束。阵亡时全队眩晕、压力+25（基础120%）",
    "On kill, +2 ACC and −2% stress until combat ends. On death, stun and 25 stress to party (120% base).",
  ],
  com_millers_pipe: [
    "击杀时自身减压2，敌方全体腐蚀2×3回合（基础120%）。阵亡时全队压力+45、防御−20%、速度−2，减益持续至任务结束",
    "On kill, heal 2 stress and blight enemies for 2 over 3 rounds (120% base). On death, party takes 45 stress, −20% PROT and −2 SPD until quest end.",
  ],
  duelist_blade_oil: [
    "击杀后4回合内下次反击暴击+100%",
    "On kill, +100% CRIT on next riposte within 4 rounds.",
  ],
  duelist_razor_hilt: [
    "反击命中附加流血2×2回合，目标被暴击概率+7%持续3回合（均为基础130%）",
    "Riposte hits bleed for 2 over 2 rounds and increase target chance to be crit by 7% for 3 rounds (130% base).",
  ],
  duelist_champions_mantle: [
    "攻击命中后激活反击2回合",
    "Activate riposte for 2 rounds on hit.",
  ],
  lifestyle_guide: [
    "完成任务获得随机怪癖（75%为正面）",
    "Quest completion grants a random quirk (75% positive).",
  ],
  criers_bell: [
    "完成任务保证触发城镇事件",
    "Quest completion guarantees a town event.",
  ],
  vice_crown: [
    "伤害最多叠5次，完成任务获得一个负面怪癖",
    "Stacks up to 5 times. Gain a negative quirk on quest completion.",
  ],
  tinker_box: [
    "完成任务获得一件随机饰品",
    "Gain a random trinket on quest completion.",
  ],
  flickering_lamplight: [
    "自身行动结束回复6生命，胜利后补充1至6次触发",
    "Heal 6 at turn end. Regain 1–6 charges after victory.",
  ],
  crumbling_timekeeper: [
    "每次完成任务后本饰品伤害再+3%、最大生命再−3%，佩戴者阵亡时销毁",
    "Each quest completed adds +3% DMG and −3% max HP. Destroyed on wearer death.",
  ],
  dark_catalyst: [
    "另一栏的饰品不消耗任务次数或触发次数",
    "Preserve charges and quest uses of the other trinket.",
  ],
  rw_warm_scarf: [
    "闪避时打乱攻击者位置（基础100%）",
    "Shuffle attacker on dodge (100% base).",
  ],
  rw_pyro_accelerant: [
    "攻击时全体敌人受减益3回合（基础120%），灼烧期间暴击−6%、被暴击概率+6%，自身灼烧2（不可抵抗）",
    "On attack, debuff enemies for 3 rounds (120% base). While burning they take −6% CRIT and +6% chance to be crit. Burn self for 2 (irresistible).",
  ],
  rw_charcoal_effigy: ["被命中时自身回复3生命", "Heal 3 when hit."],
  rw_rescuers_rucksack: [
    "使用友方技能时其他队友愈合5×1回合",
    "Friendly skills grant other heroes 5 restoration for 1 round.",
  ],
  rw_infernal_coalstone: [
    "命中时将敌方1号位击退1格、4号位拉前1格（基础130%）",
    "On hit, push rank 1 back one and pull rank 4 forward one (130% base).",
  ],
  pile_of_ash: [
    "命中灼烧2，放背包时每轮结束随机一敌灼烧2（均不可抵抗），耗尽销毁",
    "Burn for 2 on hit or burn a random enemy for 2 at round end while in inventory (irresistible). Destroyed when spent.",
  ],
  jar_of_ash: [
    "命中灼烧3（不可抵抗），战斗胜利获得一捧灰烬",
    "Burn for 3 on hit (irresistible). Gain a Pile of Ash after victory.",
  ],
  rw_set_knitted_blanket: [
    "被命中时自身灼烧1（不可抵抗）",
    "Burn self for 1 when hit (irresistible).",
  ],
  duelist_set_academie_ring: [
    "使用友方技能后自身精准+10持续2回合，攻击未命中时自身闪避−10持续4回合",
    "Friendly skills grant +10 ACC for 2 rounds. Misses cost 10 DODGE for 4 rounds.",
  ],
  duelist_set_lovers_glove: [
    "击杀后其他队友精准+7、速度+3持续3回合，攻击未命中时自身压力+7",
    "On kill, allies gain 7 ACC and 3 SPD for 3 rounds. Take 7 stress on a miss.",
  ],
};
export type Build = {
  requires?: string;
  hero: Bilingual;
  role: Bilingual;
  full: string[];
  base: string[];
  note: Bilingual;
  baseNote?: string;
};
export const builds: Build[] = [
  {
    hero: ["十字军", "Crusader"],
    role: ["圣矛兼救场", "Holy Lance and recovery"],
    full: ["focus_ring", "cc_set_cru_signed_conscription"],
    base: ["focus_ring", "ancestors_scroll"],
    note: [
      "精准兼顾圣矛与眩晕，动员章同时提高治疗和减压，不额外加压。主打眩晕可换制裁饰章。",
      "Keep accuracy while improving both healing and stress relief.",
    ],
    baseNote:
      "戒指补圣矛与眩晕所需的精准，卷轴兼顾治疗与减压。主控可换制裁饰章。",
  },
  {
    hero: ["强盗", "Highwayman"],
    role: ["突进反击", "Riposte"],
    full: ["cc_set_high_shameful_locket", "com_hwy_crystalline_gunpowder"],
    base: ["focus_ring", "ancestors_pen"],
    note: [
      "精准覆盖近远两系，火药加速开反击。两件都偏进攻，遇到高眩晕敌人用染血围巾换火药，凑套装。",
      "Open with Duelist’s Advance. Keep accuracy across melee and ranged attacks.",
    ],
    baseNote:
      "专注戒指覆盖近战和远程，蘸水笔强化突进与反击。偏重开枪可换先祖的弹丸。",
  },
  {
    hero: ["瘟疫医生", "Plague Doctor"],
    role: ["后排双晕", "Backline stun"],
    full: ["blasphemous_vial", "quick_draw_charm"],
    base: ["blasphemous_vial", "quick_draw_charm"],
    note: [
      "首轮速度+8，优先封锁后排。首轮后速度−3，长战改用先祖的手枪，遇高晕抗可换巫师药瓶。",
      "Use the first-round speed boost to stun. Switch to Ancestor’s Pistol for long fights.",
    ],
  },
  {
    hero: ["修女", "Vestal"],
    role: ["群疗兼眩晕", "Heal and stun"],
    full: ["cc_set_vest_salacious_diary", "ancestors_pistol"],
    base: ["collector_3", "ancestors_pistol"],
    note: [
      "兼顾治疗、先手和远程命中。纯治疗可换神圣卷轴，代价是降低眩晕率和伤害。",
      "Balance group healing with accuracy and speed for Dazzling Light.",
    ],
    baseNote:
      "头颅提高治疗量，手枪补速度与远程精准。合计受压+30%，压力高时可换神圣卷轴。",
  },
  {
    hero: ["麻风剑客", "Leper"],
    role: ["前排直伤", "Frontline damage"],
    full: ["focus_ring", "surgical_glove"],
    base: ["focus_ring", "surgical_glove"],
    note: [
      "近战合计精准+15、暴击+13%。有战歌或精准怪癖时，把手套换成先祖的蘸水笔追求伤害。",
      "Gain 15 melee ACC and 13% CRIT. With accuracy support, swap the gloves for Ancestor’s Pen.",
    ],
  },
  {
    hero: ["蛮族战士", "Hellion"],
    role: ["高光首位斩杀", "Bright-light finisher"],
    full: ["heavens_hairpin", "ancestors_pen"],
    base: ["heavens_hairpin", "ancestors_pen"],
    note: [
      "亮度高于75时精准+10，合计所受压力−15%。不保光时换专注戒指，打流血可选嗜血之刃。",
      "Maintain light above 75. Switch to Focus Ring in the dark.",
    ],
  },
  {
    hero: ["赏金猎人", "Bounty Hunter"],
    role: ["标记收割", "Marked targets"],
    full: ["hunters_talon", "cc_set_bh_crime_lords_molars"],
    base: ["hunters_talon", "boss_tassle"],
    note: [
      "队友先挂标记、眩晕或流血。猎手之爪增加食物消耗，长本可换专注戒指。",
      "Have allies mark first. Bring extra food for Hunter’s Talons.",
    ],
    baseNote:
      "优先收割队友已标记的目标。猎手之爪增加食物消耗，长本可改专注戒指。",
  },
  {
    hero: ["驯犬师", "Houndmaster"],
    role: ["侦察兼输出", "Scouting"],
    full: ["cc_set_hm_damning_evidence", "ancestors_pistol"],
    base: ["ancestors_map", "ancestors_pistol"],
    note: [
      "提供25%侦察和远程精准。队里已有侦察时，用尖刺项圈换掉侦察位补伤害，注意治疗损失。",
      "Scout and attack from range. Swap the scouting slot if another hero covers it.",
    ],
    baseNote:
      "地图同时补侦察与解除陷阱，手枪提高速度和远程精准。队友已有地图时换尖刺项圈。",
  },
  {
    hero: ["盗墓贼", "Grave Robber"],
    role: ["突刺爆发", "Lunge"],
    full: ["cc_set_gr_sharpened_letter_opener", "ancestors_pen"],
    base: ["focus_ring", "ancestors_pen"],
    note: [
      "突刺合计近战伤害+35%、精准+10、暴击+8%。缺侦察时第二件换摸金符。",
      "Maximize Lunge accuracy and crit. Substitute Raider’s Talisman for scouting.",
    ],
    baseNote: "精准和暴击让突刺更稳定。若还缺侦察，用摸金符替换蘸水笔。",
  },
  {
    hero: ["小丑", "Jester"],
    role: ["战歌与减压", "Stress relief"],
    full: ["bright_tambourine", "cc_set_jest_tasting_cup"],
    base: ["bright_tambourine", "ancestors_scroll"],
    note: [
      "减压量共+53%。保持亮度高于75可抵消酒杯的受压惩罚，无光改用先祖的卷轴替下手鼓。",
      "Keep torchlight above 75 to reduce stress.",
    ],
    baseNote: "两件合计减压量+45%，注意保持亮度高于75，避免低光惩罚。",
  },
  {
    hero: ["老兵", "Man-at-Arms"],
    role: ["前排控场", "Frontline stun"],
    full: ["rampart_shield", "ancestors_signet_ring"],
    base: ["rampart_shield", "focus_ring"],
    note: [
      "先命中再判眩晕，巨盾还强化位移。专职守护可改镜罩配威利伯的旗帜。",
      "Combine stun and move chance with accuracy for Rampart.",
    ],
    baseNote: "巨盾补位移和眩晕概率，戒指补精准。专职守护可换威利伯的旗帜。",
  },
  {
    hero: ["神秘学者", "Occultist"],
    role: ["前排眩晕", "Frontline stun"],
    full: ["demons_cauldron", "ancestors_signet_ring"],
    base: ["demons_cauldron", "ancestors_signet_ring"],
    note: [
      "前排要兼顾命中与生存。遇到高晕抗且队友能补精准，换一瓶黄沙叠到眩晕+50%。",
      "Keep accuracy and protection high enough to land crucial stuns.",
    ],
    baseNote: "坩埚补眩晕和减益，先祖戒指补精准和防御。小心两件合计受压+25%。",
  },
  {
    hero: ["咒缚者", "Abomination"],
    role: ["人形控制", "Human form"],
    full: ["com_abom_broken_key", "padlock_2"],
    base: ["padlock_2", "focus_ring"],
    note: [
      "合计精准+15、眩晕概率+55%、腐蚀概率+20%。敌人晕抗低时，改带先祖的蜡烛提速。",
      "Use Manacles and Beast’s Bile. Switch to speed against low stun resistance.",
    ],
    baseNote:
      "人形眩晕与腐蚀概率各加20%，戒指提高精准。以变身为主可改用抑制枷锁。",
  },
  {
    hero: ["古董商人", "Antiquarian"],
    role: ["高光闪避与辅助", "Dodge support"],
    full: ["com_ant_smoking_skull", "antiq_4"],
    base: ["camouflage_cloak", "ancestors_coat"],
    note: [
      "携带碎片尘埃才能拿到35闪避，且颅骨扣15精准。没有尘埃时用先祖的外套替代。",
      "Keep Shard Dust for the skull or high light for the cloak.",
    ],
    baseNote: "亮度高于75时合计闪避+30。若担心眩晕，可用威利伯的旗帜替换斗篷。",
  },
  {
    hero: ["弩手", "Arbalest"],
    role: ["四号位射击", "Rank 4 damage"],
    full: ["boss_prophet", "com_arb_keening_bolts"],
    base: ["boss_prophet", "wrathful_bandana"],
    note: [
      "眼睛补精准和速度，箭矢加伤暴且保留治疗。攻击可能加压，纯标记队也可换睡前故事。",
      "Stay in rank 4. The bandana cuts healing, while the bolts can cause stress.",
    ],
    baseNote:
      "固定四号位获得伤害、速度和精准。头巾让治疗量减半，需要副治疗时换先祖的弹丸。",
  },
  {
    hero: ["火枪手", "Musketeer"],
    role: ["四号位标记射击", "Rank 4 marks"],
    full: ["boss_prophet", "cc_set_musk_silver_bullet"],
    base: [],
    note: [
      "队友先标记，枪弹再加精准和暴击。没有稳定标记时用先祖的弹丸，不承担随机换目标的风险。",
      "Mark targets first, or use Ancestor’s Musket Ball instead.",
    ],
  },
  {
    hero: ["苦修者", "Flagellant"],
    role: ["流血兼承伤", "Bleed and tank"],
    full: ["cc_set_flag_shard_of_glass", "cc_set_flag_chipped_tooth"],
    base: [],
    note: [
      "流血概率+35%、最大生命+20%、套装致死抗性+10%。自身流血抗性下降，打高流血敌人要备绷带。",
      "The set boosts Death Blow Resist. Bring bandages for reduced bleed resistance.",
    ],
  },
  {
    hero: ["破盾者", "Shieldbreaker"],
    requires: "shieldbreaker",
    role: ["穿刺直伤", "Pierce"],
    full: ["focus_ring", "ancestors_pen"],
    base: [],
    note: [
      "舞步换位也能稳定吃到近战收益。打腐蚀可用黑耀石匕首替换笔，幽灵矛尖有5%随机选敌风险。",
      "Reliable melee bonuses in any rank. Swap in Obsidian Dagger for blight.",
    ],
  },
  {
    hero: ["决斗家", "Duelist"],
    role: ["二号位反击", "Rank 2 riposte"],
    full: ["duelist_champions_mantle", "focus_ring"],
    base: [],
    note: [
      "攻击命中可开反击，二、四号位有伤害加成。一、三号位会再扣闪避，频繁换位时改用锋锐护手。",
      "Attack from rank 2 or 4. Ranks 1 and 3 incur a dodge penalty.",
    ],
  },
  {
    hero: ["逃离者", "Runaway"],
    role: ["远程灼烧", "Burn"],
    full: ["rw_set_carved_toy", "rw_set_knitted_blanket"],
    base: [],
    note: [
      "套装施加灼烧量+50%，玩具补远程精准。毯子被命中会自燃，可用潜行减少挨打。",
      "Use stealth to avoid the blanket’s self-burn. The set boosts burn by 50%.",
    ],
  },
  {
    hero: ["夜萤", "Hotaru"],
    role: ["混合输出", "Hybrid"],
    full: ["Hotaru_1", "Hotaru_2"],
    base: [],
    note: [
      "两件凑齐暴击+40%，同时兼顾攻击和生存。注意它们使用水晶分类，槽1的获取途径未验证。",
      "The set adds 40% CRIT. Availability without the shard shop is unverified.",
    ],
  },
  {
    hero: ["时崎狂三", "Kurumi"],
    role: ["标记续航", "Marks and sustain"],
    full: ["Kurumi_trinket1", "Kurumi_trinket2"],
    base: [],
    note: [
      "两件提供持续愈合3，缓解攻击和友方技能的生命消耗。低血时要留意连续行动。",
      "Restoration offsets HP costs. Watch for multiple actions at low health.",
    ],
  },
  {
    hero: ["玛丽卡", "Marika"],
    role: ["前排承伤", "Frontline tank"],
    full: ["Marika_Trinket_1", "recovery_charm"],
    base: [],
    note: [
      "烙印大幅增加最大生命，挂坠补偿部分受治疗惩罚。若主要负责治疗，可换恩惠露滴护符。",
      "Offset part of the healing penalty with Recovery Charm.",
    ],
  },
  {
    hero: ["菈妮", "Ranni"],
    role: ["远程输出", "Ranged damage"],
    full: ["Ranni_Thirket_1", "ancestors_pistol"],
    base: [],
    note: [
      "大剑补伤害与精准，手枪补先手。命中充足时换先祖的弹丸，不依赖第三个饰品栏。",
      "Balance accuracy and speed. Swap the pistol for a musket ball if accuracy is covered.",
    ],
  },
];
