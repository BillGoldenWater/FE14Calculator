/*
 *  Copyright 2023 Golden_Water, 火纹梅戚
 *  SPDX-License-Identifier: AGPL-3.0-only
 */

use leptos::*;

use fe14_calculator_core::character::character_with_undo::{
  CharacterOperationItem, CharacterWithUndo, UndoOrRedo,
};
use fe14_calculator_core::character::{Character, CHARACTERS};
use fe14_calculator_core::class::{Class, CLASSES};
use fe14_calculator_core::stats::Stats;
use fe14_calculator_core::utils::get_pure_name;

//noinspection DuplicatedCode
#[component]
pub fn App(cx: Scope) -> impl IntoView {
  let rw_character = create_rw_signal(
    cx,
    CharacterWithUndo::new(CHARACTERS.get(0).cloned().unwrap()),
  );
  let (enhanced, set_enhanced) = create_signal(cx, false);
  let (doubled, set_doubled) = create_signal(cx, false);
  let (show_char_picker, set_show_char_picker) = create_signal(cx, false);

  let update_msg_box = move |msg: String| {
    if let Some(window) = web_sys::window() {
      let _ = window.alert_with_message(&msg);
    }
  };

  let character = move || rw_character.get().get();

  let cur_character = move || character().name;
  let cur_class = move || character().cur_attribute.class;

  let avatar = move || format!("public/avatar/{}.webp", character().name);

  let lv = move || character().get_lv();
  let lv_max = move || character().get_max_lv().unwrap();
  let hlv = move || character().get_hlv();

  let lvl_up = move |_| {
    rw_character.update(|character| {
      let result = character.level_up(enhanced.get(), doubled.get());
      if let Err(err) = result {
        update_msg_box(err.to_string());
      }
    })
  };
  let reset = move |_| {
    rw_character.update(|character| {
      if let Some(window) = web_sys::window() {
        if !window
          .confirm_with_message("将重置为此角色的初期兵种、等级\n此操作不可撤销")
          .unwrap_or(false)
        {
          return;
        }
      }
      *character = CharacterWithUndo::new(character.get().init().unwrap());
    })
  };

  let select_character = move |target_character: String| {
    rw_character.set(CharacterWithUndo::new(
      Character::find(&target_character).unwrap().clone(),
    ))
  };
  let select_class = move |target_class: String| {
    rw_character.update(|character| {
      let result = character.change_class(Class::find(&target_class).unwrap());
      if let Err(err) = result {
        update_msg_box(err.to_string());
      }
    })
  };
  let use_second_seal = move |_| {
    rw_character.update(|character| {
      let result =
        character.change_class(Class::find(&character.get().cur_attribute.class).unwrap());
      if let Err(err) = result {
        update_msg_box(err.to_string());
      }
    })
  };

  let character_options: Vec<SelectOption> = CHARACTERS
    .iter()
    .map(|it| SelectOption {
      label: it.name.clone(),
      disabled: false,
      title: None,
    })
    .collect();
  let class_options = move || {
    let ch = character();
    let mut options = CLASSES
      .iter()
      .map(|cls| match ch.validate_change_class(cls) {
        Ok(()) => SelectOption {
          label: cls.name.clone(),
          disabled: false,
          title: None,
        },
        Err(err) => SelectOption {
          label: cls.name.clone(),
          disabled: true,
          title: Some(err.to_string()),
        },
      })
      .collect::<Vec<_>>();
    options.sort_by_key(|option| option.disabled);
    options
  };

  let lvlLimitReachedClass = move || {
    if character().get_lv() == character().get_max_lv().unwrap() {
      "limitReached"
    } else {
      ""
    }
  };

  let character_cards = move || {
    let selected = cur_character();
    CHARACTERS
      .iter()
      .map(|it| {
        let name = it.name.clone();
        let name_for_click = name.clone();
        let is_selected = selected == name;
        let card_class = if is_selected {
          "charCard charCardActive"
        } else {
          "charCard"
        };
        let avatar_src = format!("public/avatar/{}.webp", name);

        view! { cx,
          <button
            class=card_class
            on:click=move |_| {
              rw_character.set(CharacterWithUndo::new(
                Character::find(&name_for_click).unwrap().clone(),
              ));
              set_show_char_picker.set(false);
            }
          >
            <img class="charCardAvatar" src=avatar_src loading="lazy"/>
            <span class="charCardName">{name}</span>
          </button>
        }
      })
      .collect::<Vec<_>>()
  };

  view! { cx,
    <div class="root">
      <div class="panel characterClassPanel">
        <div class="selectionStack">
          <button
            class="avatarBtn"
            title="点击展开全部角色"
            on:click=move |_| set_show_char_picker.update(|v| *v = !*v)
          >
            <img class="avatar" src=avatar/>
            <span class="avatarHint">"全部"</span>
          </button>
          <LabeledSelect
            label="角色: "
            options=Signal::derive(cx, move || character_options.clone())
            value=Signal::derive(cx, cur_character)
            on_change=select_character
          />
          <LabeledSelect
            label="兵种: "
            options=Signal::derive(cx, class_options)
            value=Signal::derive(cx, cur_class)
            on_change=select_class
          />
          <button on:click=use_second_seal>"横转 满级->1级"</button>
        </div>
      </div>
      <div class="panel levelPanel">
        <div class="statItem">
          <span>"LV: "<span class={lvlLimitReachedClass}>{lv}</span><span class="secondaryText">"/"{lv_max}</span></span>
        </div>
        <div class="levelMetrics">
          <div class="statItem">"隐藏LV: "{hlv}</div>
          <div class="statItem">"总LV: "{move || lv() + hlv()}</div>
        </div>
      </div>
      <div class="panel actionPanel">
        <button on:click=lvl_up>"升级"</button>
        <button
          class=move || if enhanced.get() { "toggleOn" } else { "" }
          on:click=move |_| set_enhanced.update(|it| *it = !*it)
        >
          {move || if enhanced.get() { "星玉加护：开" } else { "星玉加护：关" }}
        </button>
        <button on:click=reset>"重置"</button>
        <button
          class=move || if doubled.get() { "toggleOn" } else { "" }
          on:click=move |_| set_doubled.update(|it| *it = !*it)
        >
          {move || if doubled.get() { "努力才能：开" } else { "努力才能：关" }}
        </button>
      </div>
      <Stats character=Signal::derive(cx, character)/>
      <OperationHistory rw_character=rw_character/>
      {move || {
        if show_char_picker.get() {
          view! { cx,
            <div class="charPickerOverlay" on:click=move |_| set_show_char_picker.set(false)>
              <div class="charPickerModal" on:click=|ev| ev.stop_propagation()>
                <div class="charPickerHeader">
                  <span class="charPickerTitle">"选择角色"</span>
                  <button class="charPickerClose" on:click=move |_| set_show_char_picker.set(false)>"关闭"</button>
                </div>
                <div class="charGrid">
                  {character_cards()}
                </div>
              </div>
            </div>
          }.into_view(cx)
        } else {
          view! { cx, <></> }.into_view(cx)
        }
      }}
    </div>
  }
}

#[component]
fn Stats(cx: Scope, #[prop(into)] character: Signal<Character>) -> impl IntoView {
  let values = move || {
    let character = character.get();
    Stats::fields()
      .into_iter()
      .map(|it| {
        let label = Stats::get_l10n(it);
        let stat = character.get_total_stat(it).unwrap();
        let limit = character.get_upper_limit(it).unwrap();
        let limitReachedClass = if stat == limit { "limitReached" } else { "" };

        view! {cx,
          <div class="statItem">
            <span>{label}": "</span>
            <span>
              <span class={limitReachedClass}>{format!("{:.2}", stat as f64 / 100.0)}</span>
              <span class="secondaryText">"/"{limit / 100}</span>
            </span>
          </div>
        }
      })
      .collect::<Vec<_>>()
  };

  view! { cx,
    <div class="panel">
      {values}
    </div>
  }
}

#[component]
fn OperationHistory(cx: Scope, rw_character: RwSignal<CharacterWithUndo>) -> impl IntoView {
  let items = move || {
    rw_character
      .get()
      .get_operations()
      .into_iter()
      .rev()
      .map(|it| {
        let (need, content) = match it {
          CharacterOperationItem::LevelUp {
            need,
            cur_class,
            cur_lvl,
            is_max,
          } => (
            need,
            view! {cx,
              <>
                {format!(
                  "{} Lv. {prev_lvl} -> ",
                  get_pure_name(&cur_class.name),
                  prev_lvl = (cur_lvl - 1).max(1),
                )}<span class={if is_max {"limitReached"} else {""}}>{cur_lvl}</span>
              </>
            },
          ),
          CharacterOperationItem::ChangeClass {
            need,
            prev_class,
            prev_lv,
            prev_is_max,
            dst_class,
            dst_lv,
          } => (
            need,
            view! {cx,
              <>
                {get_pure_name(&prev_class.name)}" Lv."<span class={if prev_is_max {"limitReached"} else {""}}>{prev_lv}</span>
                " -> "
                {get_pure_name(&dst_class.name)}" Lv."{dst_lv}
              </>
            },
          ),
        };

        let (num, move_one): (i32, fn(&mut CharacterWithUndo) -> ()) = match need {
          UndoOrRedo::Undo(size) => (size, CharacterWithUndo::undo),
          UndoOrRedo::Redo(size) => (size, CharacterWithUndo::redo),
        };
        let is_current = num == 0;

        let move_to = move |_| {
          rw_character.update(|character| {
            for _ in 0..num {
              move_one(character)
            }
          });
        };

        view! { cx,
          <button class="historyItem" on:click=move_to>
            <span class={if is_current {""} else {"secondaryText"}}>
              {content}
            </span>
          </button>
        }
      })
      .collect::<Vec<_>>()
  };

  view! { cx,
    <div class="panel">
      <div class="historyList">{items}</div>
    </div>
  }
}

#[derive(Clone, PartialEq)]
struct SelectOption {
  label: String,
  disabled: bool,
  title: Option<String>,
}

#[component]
fn LabeledSelect<F>(
  cx: Scope,
  label: &'static str,
  #[prop(into)] options: Signal<Vec<SelectOption>>,
  #[prop(into)] value: Signal<String>,
  on_change: F,
) -> impl IntoView
where
  F: Fn(String) + Copy + 'static,
{
  view! { cx,
    <div class="selectRow">
      <span class="inputLabel">{label}</span>
      <CustomSelect options=options value=value on_change=on_change/>
    </div>
  }
}

#[component]
fn CustomSelect<F>(
  cx: Scope,
  #[prop(into)] options: Signal<Vec<SelectOption>>,
  #[prop(into)] value: Signal<String>,
  on_change: F,
) -> impl IntoView
where
  F: Fn(String) + Copy + 'static,
{
  let (open, set_open) = create_signal(cx, false);
  let (hovered_tooltip, set_hovered_tooltip) =
    create_signal(cx, Option::<(String, i32, i32)>::None);
  let min_width = move || {
    let max_chars = options
      .get()
      .iter()
      .map(|option| option.label.chars().count())
      .max()
      .unwrap_or(1);
    format!("min-width: {max_chars}em;")
  };

  view! { cx,
    <div class="customSelectWrap">
      <button
        type="button"
        class=move || if open.get() { "customSelectBtn customSelectBtnOpen" } else { "customSelectBtn" }
        on:click=move |_| {
          set_hovered_tooltip.set(None);
          set_open.update(|v| *v = !*v);
        }
      >
        <span class="customSelectText" style=min_width>
          {move || value.get()}
        </span>
        <svg class="customSelectArrow" viewBox="0 0 20 20" fill="currentColor" width="18" height="18">
          <path fill-rule="evenodd" d="M5.23 7.21a.75.75 0 011.06.02L10 11.168l3.71-3.938a.75.75 0 111.08 1.04l-4.25 4.5a.75.75 0 01-1.08 0l-4.25-4.5a.75.75 0 01.02-1.06z" clip-rule="evenodd"/>
        </svg>
      </button>
      {move || {
        if open.get() {
          let current = value.get();
          let items = options
            .get()
            .into_iter()
            .map(|opt| {
              let label = opt.label;
              let opt_click = label.clone();
              let is_active = label == current;
              let disabled = opt.disabled;
              let reason = opt.title;
              let reason_enter = reason.clone();
              let reason_move = reason.clone();
              let reason_click = reason.clone();
              let item_class = match (is_active, disabled) {
                (true, true) => "customSelectOption customSelectOptionActive customSelectOptionDisabled",
                (true, false) => "customSelectOption customSelectOptionActive",
                (false, true) => "customSelectOption customSelectOptionDisabled",
                (false, false) => "customSelectOption",
              };
              view! { cx,
                <div
                  class="customSelectOptionWrap"
                  on:mouseenter=move |ev| {
                    if let Some(msg) = reason_enter.clone() {
                      set_hovered_tooltip.set(Some((msg, ev.client_x(), ev.client_y())));
                    } else {
                      set_hovered_tooltip.set(None);
                    }
                  }
                  on:mousemove=move |ev| {
                    if let Some(msg) = reason_move.clone() {
                      set_hovered_tooltip.set(Some((msg, ev.client_x(), ev.client_y())));
                    }
                  }
                  on:mouseleave=move |_| set_hovered_tooltip.set(None)
                  on:click=move |ev| {
                    if let Some(msg) = reason_click.clone() {
                      set_hovered_tooltip.set(Some((msg, ev.client_x(), ev.client_y())));
                    }
                  }
                >
                  <button
                    type="button"
                    class=item_class
                    disabled=disabled
                    on:click=move |_| {
                      if !disabled {
                        on_change(opt_click.clone());
                        set_hovered_tooltip.set(None);
                        set_open.set(false);
                      }
                    }
                  >
                    <span>{label}</span>
                  </button>
                </div>
              }
            })
            .collect::<Vec<_>>();

          view! { cx,
            <>
              <div
                class="customSelectBackdrop"
                on:click=move |_| {
                  set_hovered_tooltip.set(None);
                  set_open.set(false);
                }
              ></div>
              {move || hovered_tooltip.get().map(|(msg, x, y)| {
                let vw = web_sys::window()
                  .and_then(|w| w.inner_width().ok())
                  .and_then(|v| v.as_f64())
                  .unwrap_or(800.0) as i32;
                let left = (x + 12).min((vw - 260).max(12)).max(12);
                let style = if y < 70 {
                  format!("left: {}px; top: {}px; transform: translateY(14px);", left, y)
                } else {
                  format!("left: {}px; top: {}px; transform: translateY(calc(-100% - 10px));", left, y)
                };
                view! { cx,
                  <div class="customSelectTooltip" style=style>{msg}</div>
                }
              })}
              <div class="customSelectMenu">{items}</div>
            </>
          }.into_view(cx)
        } else {
          view! { cx, <></> }.into_view(cx)
        }
      }}
    </div>
  }
}
