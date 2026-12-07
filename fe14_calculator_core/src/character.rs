/*
 *  Copyright 2023 Golden_Water, 火纹梅戚
 *  SPDX-License-Identifier: AGPL-3.0-only
 */

use std::fmt::{Debug, Display, Formatter};

use once_cell::sync::Lazy;
use serde::Deserialize;

use crate::attribute::Attribute;
use crate::class::{Class, CLASSES};
use crate::class_type::ClassType;
use crate::stats::Stats;

pub mod character_with_undo;

pub static CHARACTERS: Lazy<Vec<Character>> = Lazy::new(|| {
  serde_json::from_str::<Vec<Character>>(include_str!("character.json"))
    .expect("failed to load character")
    .into_iter()
    .map(Character::init)
    .collect::<ChResult<Vec<_>>>()
    .expect("failed to initialize characters")
});

#[derive(Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct Character {
  pub name: String,
  pub growth_rate: Stats,
  pub correctness: Stats,
  pub init_attribute: Attribute,
  #[serde(default)]
  pub cur_attribute: Attribute,
}

impl Character {
  pub fn find(character_name: &str) -> Option<&Character> {
    CHARACTERS.iter().find(|it| it.name.eq(&character_name))
  }

  fn cur_stat(&mut self, stat: &str) -> &mut i32 {
    self.cur_attribute.stats.get_mut(stat)
  }

  fn limit_stats(&mut self, stat: &str) -> ChResult<()> {
    *self.cur_stat(stat) =
      self.get_upper_limit(stat)?.min(self.get_total_stat(stat)?) - self.get_cor_stat(stat)?;

    Ok(())
  }

  pub fn init(mut self) -> ChResult<Self> {
    self.cur_attribute = self.init_attribute.clone();
    for stat in Stats::fields() {
      *self.cur_stat(stat) += self.growth_rate.get(stat);
      self.limit_stats(stat)?;
    }

    Ok(self)
  }

  fn get_current_class(&self) -> ChResult<Class> {
    CLASSES
      .iter()
      .find(|it| it.name.eq(&self.cur_attribute.class))
      .cloned()
      .ok_or(CharacterError::InvalidCurrentClass(
        self.cur_attribute.class.clone(),
      ))
  }

  pub fn get_max_lv(&self) -> ChResult<i32> {
    Ok(if self.get_current_class()?.r#type == ClassType::Special {
      40
    } else {
      20
    })
  }

  pub fn get_upper_limit(&self, stat: &str) -> ChResult<i32> {
    Ok(self.get_current_class()?.upper_limit.get(stat) + self.correctness.get(stat))
  }

  fn get_cor_stat(&self, stat: &str) -> ChResult<i32> {
    Ok(self.get_current_class()?.correctness.get(stat))
  }

  pub fn get_total_stat(&self, stat: &str) -> ChResult<i32> {
    Ok(
      (self.cur_attribute.stats.get(stat) + self.get_current_class()?.correctness.get(stat))
        .min(self.get_upper_limit(stat)?),
    )
  }

  pub fn get_total_stats(&self) -> ChResult<Stats> {
    let mut stats = Stats::default();
    for field in Stats::fields() {
      *stats.get_mut(field) = self.get_total_stat(field)?
    }
    Ok(stats)
  }

  fn calculate_growth(&self, stat: &str, enhanced: bool, doubled: bool) -> ChResult<i32> {
    let doubled_index = if doubled { 2 } else { 1 };
    let enhanced_index = if enhanced { 1 } else { 0 };

    Ok(
      self.growth_rate.get(stat)
        + self.get_current_class()?.growth_rate.get(stat) * doubled_index
        + 15 * enhanced_index,
    )
  }

  pub fn level_up(&mut self, enhanced: bool, doubled: bool) -> ChResult<()> {
    if self.get_lv() >= self.get_max_lv()? {
      return Err(CharacterError::MaxLevelReached(self.get_max_lv()?));
    }

    self.cur_attribute.lv += 1;
    for stat in Stats::fields() {
      if self.get_upper_limit(stat)? <= self.get_total_stat(stat)? {
        continue;
      }

      *self.cur_stat(stat) += self.calculate_growth(stat, enhanced, doubled)?;
      self.limit_stats(stat)?;
    }

    Ok(())
  }

  pub fn get_lv(&self) -> i32 {
    self.cur_attribute.lv
  }

  pub fn get_hlv(&self) -> i32 {
    self.cur_attribute.hlv
  }

  fn get_total_lv(&self) -> i32 {
    self.get_lv() + self.get_hlv()
  }

  /// Validates whether this character can currently change to `dst_class`.
  pub fn validate_change_class(&self, dst_class: &Class) -> ChResult<()> {
    if let Some(owner) = dst_class.exclusive_owner() {
      if owner != self.name {
        return Err(CharacterError::ExclusiveClassNotAllowed {
          class: dst_class.name.clone(),
          owner: owner.to_string(),
        });
      }
    }

    let cur_cls = self.get_current_class()?;

    if cur_cls.eq(dst_class) && self.get_max_lv()? > self.get_lv() {
      return Err(CharacterError::UseSecondSealWhenNotMaxLvl {
        class: cur_cls.name,
        current: self.get_lv(),
        required: self.get_max_lv()?,
      });
    }
    if dst_class.r#type == ClassType::Advanced {
      if cur_cls.r#type == ClassType::Special && self.get_lv() < 21 {
        return Err(CharacterError::ChangeToAdvWhenSpecialAndLvlNotMeet(
          self.get_lv(),
        ));
      }
      if cur_cls.r#type == ClassType::Basic {
        if self.get_lv() < 10 {
          return Err(CharacterError::ChangeToAdvWhenBasicAndLvlNotMeet(
            self.get_lv(),
          ));
        }
        let allowed = cur_cls.promoted_classes();
        if !dst_class.is_dlc_free_promotion() && !allowed.contains(&dst_class.name.as_str()) {
          return Err(CharacterError::InvalidPromotionFromBasic {
            cur_class: cur_cls.name,
            dst_class: dst_class.name.clone(),
            allowed: allowed.join(" / "),
          });
        }
      }
    }

    Ok(())
  }

  pub fn change_class(&mut self, dst_class: &Class) -> ChResult<()> {
    self.validate_change_class(dst_class)?;

    let cur_cls = self.get_current_class()?;

    let mut lv = 1;

    if dst_class.r#type == ClassType::Special {
      if cur_cls.r#type == ClassType::Advanced {
        lv = 21;
      } else if cur_cls.r#type == ClassType::Special && self.get_lv() >= 21 {
        lv = 21
      }
    }

    self.cur_attribute.class = dst_class.name.clone();
    self.cur_attribute.hlv = (self.get_total_lv() - lv).max(0);
    self.cur_attribute.lv = lv;

    Ok(())
  }
}

impl Display for Character {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    writeln!(f, "name: {}", self.name)?;
    writeln!(f, "level: {}", self.get_lv())?;
    writeln!(f, "hidden_level: {}", self.get_hlv())?;
    writeln!(f, "class: {}", self.cur_attribute.class)?;

    writeln!(
      f,
      "{:#?}",
      self.get_total_stats().map_err(|_| std::fmt::Error)?
    )
  }
}

type ChResult<T> = Result<T, CharacterError>;

#[derive(thiserror::Error, Debug)]
pub enum CharacterError {
  #[error("invalid current class {0}")]
  InvalidCurrentClass(String),
  #[error("已达到等级上限 LV.{0}")]
  MaxLevelReached(i32),
  #[error("转职为 {class} 需要 {class} LV.{required}, 当前LV.{current}")]
  UseSecondSealWhenNotMaxLvl {
    class: String,
    current: i32,
    required: i32,
  },
  #[error("转职高级兵种需要特殊兵种 LV.21, 当前 LV.{0}")]
  ChangeToAdvWhenSpecialAndLvlNotMeet(i32),
  #[error("转职高级兵种需要基础兵种 LV.10, 当前 LV.{0}")]
  ChangeToAdvWhenBasicAndLvlNotMeet(i32),
  #[error("基础兵种 {cur_class} 只能上级转职为 {allowed}，无法直接转为 {dst_class}")]
  InvalidPromotionFromBasic {
    cur_class: String,
    dst_class: String,
    allowed: String,
  },
  #[error("{class} 为 {owner} 的专属职业，无法转职")]
  ExclusiveClassNotAllowed { class: String, owner: String },
}
