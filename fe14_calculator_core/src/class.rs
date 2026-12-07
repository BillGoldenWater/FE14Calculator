/*
 *  Copyright 2023 Golden_Water, 火纹梅戚
 *  SPDX-License-Identifier: AGPL-3.0-only
 */

use crate::class_type::ClassType;
use once_cell::sync::Lazy;
use serde::Deserialize;

use crate::stats::Stats;

pub static CLASSES: Lazy<Vec<Class>> = Lazy::new(|| {
  serde_json::from_str::<Vec<Class>>(include_str!("class.json")).expect("failed to load class")
});

#[derive(Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct Class {
  pub name: String,
  pub r#type: ClassType,
  pub correctness: Stats,
  pub growth_rate: Stats,
  pub upper_limit: Stats,
}

impl Class {
  pub fn find(class_name: &str) -> Option<&'static Class> {
    CLASSES.iter().find(|it| it.name.eq(class_name))
  }

  /// Returns the exclusive character name if this class is character-specific.
  pub fn exclusive_owner(&self) -> Option<&'static str> {
    match self.name.as_str() {
      "神龙之子（主角琉尔）" | "神龙之王" => Some("琉尔"),
      "王室贵族（锡莉奴）" | "弗罗刺祝" => Some("锡莉奴"),
      "王室贵族（阿尔弗雷德）" | "阿巴尼尔" => Some("阿尔弗雷德"),
      "领主（史塔卢克）" | "狙击兵" => Some("史塔卢克"),
      "领主（帝亚曼德）" | "继承者" => Some("帝亚曼德"),
      "驯兽师（艾比）" | "林德普尔姆" => Some("艾比"),
      "驯兽师（奥尔坦希亚）" | "斯雷普尼尔" => Some("奥尔坦希亚"),
      "义警队（蜜丝提拉）" | "草叉枪兵" => Some("蜜丝提拉"),
      "义警队（佛贾特）" | "邱比特" => Some("佛贾特"),
      "舞蹈家（赛安达斯）" => Some("赛安达斯"),
      "邪龙之女（贝珥）" => Some("贝珥"),
      "邪龙之女（爱尔）" => Some("爱尔"),
      "邪龙之子（拉法尔）" => Some("拉法尔"),
      "美露莘（赛勒斯提雅）" => Some("赛勒斯提雅"),
      _ => None,
    }
  }

  /// Returns whether the given character is allowed to use this class.
  pub fn is_available_for(&self, character_name: &str) -> bool {
    match self.exclusive_owner() {
      Some(owner) => owner == character_name,
      None => true,
    }
  }

  /// Returns the corresponding advanced classes that a basic class can promote into.
  pub fn promoted_classes(&self) -> &'static [&'static str] {
    match self.name.as_str() {
      "神龙之子（主角琉尔）" => &["神龙之王"],
      "王室贵族（锡莉奴）" => &["弗罗刺祝"],
      "王室贵族（阿尔弗雷德）" => &["阿巴尼尔"],
      "领主（史塔卢克）" => &["狙击兵"],
      "领主（帝亚曼德）" => &["继承者"],
      "驯兽师（艾比）" => &["林德普尔姆"],
      "驯兽师（奥尔坦希亚）" => &["斯雷普尼尔"],
      "义警队（蜜丝提拉）" => &["草叉枪兵"],
      "义警队（佛贾特）" => &["邱比特"],
      "刀剑战士" => &["刀剑将领", "无畏英雄"],
      "枪战士" => &["枪斗士", "皇家骑士"],
      "斧战士" => &["狂斗士", "勇士"],
      "弓箭手" => &["狙击手", "弓骑士"],
      "重剑兵" | "重枪兵" | "重斧兵" => &["将军", "英勇骑士"],
      "剑骑士" | "枪骑士" | "斧骑士" => &["圣骑士", "狼骑士"],
      "剑飞马骑士" | "枪飞马骑士" | "斧飞马骑士" => &["格里芬骑士", "飞龙骑士"],
      "魔法师" => &["圣者", "魔法师骑士"],
      "僧侣" => &["僧侣大师", "主教"],
      _ => &[],
    }
  }

  /// Returns whether this advanced class is a DLC class that any Lv.10+ basic class can promote into directly.
  pub fn is_dlc_free_promotion(&self) -> bool {
    matches!(self.name.as_str(), "附魔师" | "魔法加农炮兵")
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::character::{Character, CHARACTERS};

  #[test]
  fn exclusive_owners_and_classes_are_valid() {
    let mut exclusive_count = 0;
    for cls in CLASSES.iter() {
      if let Some(owner) = cls.exclusive_owner() {
        exclusive_count += 1;
        assert!(
          Character::find(owner).is_some(),
          "Owner {owner} for class {} not found in CHARACTERS",
          cls.name
        );
      }
    }
    assert_eq!(exclusive_count, 23);

    for ch in CHARACTERS.iter() {
      let init_cls = Class::find(&ch.init_attribute.class).unwrap();
      assert!(
        init_cls.is_available_for(&ch.name),
        "{} should be allowed to use its init class {}",
        ch.name,
        init_cls.name
      );
    }
  }

  #[test]
  fn cannot_change_into_other_characters_exclusive_class() {
    let mut alear = Character::find("琉尔").unwrap().clone();
    let celine_cls = Class::find("弗罗刺祝").unwrap();
    assert!(alear.change_class(celine_cls).is_err());

    let generic_cls = Class::find("刀剑战士").unwrap();
    assert!(alear.change_class(generic_cls).is_ok());
  }

  #[test]
  fn basic_lv10_can_only_promote_to_corresponding_advanced_class() {
    use crate::class_type::ClassType;

    for cls in CLASSES.iter() {
      if cls.r#type == ClassType::Basic {
        let promoted = cls.promoted_classes();
        assert!(!promoted.is_empty(), "{} has no promoted_classes", cls.name);
        for target in promoted {
          assert!(
            Class::find(target).is_some(),
            "Promoted class {target} for {} not found",
            cls.name
          );
        }
      }
    }

    let mut alear = Character::find("琉尔").unwrap().clone();
    for _ in 0..9 {
      alear.level_up(false, false).unwrap();
    }
    assert_eq!(alear.get_lv(), 10);

    // Cannot jump directly from 神龙之子（主角琉尔） to 圣骑士
    let paladin = Class::find("圣骑士").unwrap();
    assert!(alear.change_class(paladin).is_err());

    // Can promote directly to DLC classes 附魔师 / 魔法加农炮兵 at Lv.10
    let mut alear_dlc = alear.clone();
    assert!(alear_dlc
      .change_class(Class::find("附魔师").unwrap())
      .is_ok());
    let mut alear_cannon = alear.clone();
    assert!(alear_cannon
      .change_class(Class::find("魔法加农炮兵").unwrap())
      .is_ok());

    // Can promote to 神龙之王
    let divine_dragon = Class::find("神龙之王").unwrap();
    assert!(alear.change_class(divine_dragon).is_ok());

    // After promoting to 神龙之王 (Advanced), can now change to 圣骑士
    assert!(alear.change_class(paladin).is_ok());
  }
}
