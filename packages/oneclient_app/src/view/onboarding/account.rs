use freya::prelude::*;
use freya::query::MutationStateData;
use oneclient_auth::MinecraftAccount;

use crate::components::{Avatar, Button, Icon, IconType, TextInput, use_microsoft_login};
use crate::hooks::{
    AddOfflineAccountKeys, try_default_account, use_add_offline_account, use_current_account,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();
        let msa = use_microsoft_login();
        let add_offline = use_add_offline_account();
        let mut offline_username = use_state(String::new);
        let mut show_offline = use_state(|| false);

        let account = try_default_account(&account_query);
        let has_account = account.is_some();

        let offline_name = offline_username.read().trim().to_string();
        let offline_valid = oneclient_auth::validate_offline_username(&offline_name).is_ok();
        let offline_pending = matches!(
            &*add_offline.read().state(),
            MutationStateData::Loading { .. }
        );
        let offline_error = match &*add_offline.read().state() {
            MutationStateData::Settled { res: Err(err), .. } => Some(err.to_string()),
            MutationStateData::Loading { res: Some(Err(err)) } => Some(err.to_string()),
            _ => None,
        };

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(24.)
            .child(step_heading(
                t("oneclient.onboarding.account.title"),
                t("oneclient.onboarding.account.subtitle"),
            ))
            .child(match &account {
                Some(account) => account_preview(account).into_element(),
                None => {
                    let start = msa.clone();
                    let username_for_add = offline_username.clone();
                    let add_offline_action = add_offline.clone();
                    let mut show_offline_action = show_offline.clone();

                    rect()
                        .vertical()
                        .width(Size::fill())
                        .spacing(16.)
                        .child(sign_in_card(msa.pending, msa.error.clone(), move |_| start.start()))
                        .child(
                            Button::new()
                                .secondary()
                                .large()
                                .on_press(move |_| show_offline_action.set(true))
                                .child(Icon::new(IconType::Plus).size(16.))
                                .text(t("oneclient.settings.accounts.add_offline")),
                        )
                        .maybe_child(show_offline.read().then(|| {
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .spacing(12.)
                                .padding(Gaps::new_all(16.))
                                .corner_radius(rounded(12.))
                                .background(colors::page_elevated())
                                .border(border_all_color(1., colors::component_border()))
                                .child(
                                    label()
                                        .text(t("oneclient.settings.accounts.offline.title"))
                                        .font_size(text_size(16.))
                                        .font_weight(FontWeight::SEMI_BOLD)
                                        .color(colors::fg_primary()),
                                )
                                .child(TextInput::new(username_for_add.clone()).placeholder(
                                    t("oneclient.settings.accounts.offline.username_placeholder"),
                                ))
                                .maybe_child(offline_error.clone().map(|message| {
                                    rect()
                                        .horizontal()
                                        .cross_align(Alignment::Center)
                                        .spacing(6.)
                                        .child(
                                            Icon::new(IconType::AlertTriangle)
                                                .size(13.)
                                                .color(colors::danger()),
                                        )
                                        .child(
                                            label()
                                                .text(message)
                                                .font_size(text_size(12.))
                                                .color(colors::danger()),
                                        )
                                        .into_element()
                                }))
                                .child(
                                    rect()
                                        .horizontal()
                                        .width(Size::fill())
                                        .main_align(Alignment::End)
                                        .spacing(8.)
                                        .child(
                                            Button::new()
                                                .ghost()
                                                .on_press({
                                                    let mut show = show_offline.clone();
                                                    move |_| show.set(false)
                                                })
                                                .text(t("oneclient.common.cancel")),
                                        )
                                        .child(
                                            Button::new()
                                                .primary()
                                                .enabled(offline_valid && !offline_pending)
                                                .on_press(move |_| {
                                                    let username = username_for_add.peek().trim().to_string();
                                                    if !username.is_empty() {
                                                        add_offline_action.mutate(AddOfflineAccountKeys { username });
                                                    }
                                                })
                                                .child(Icon::new(IconType::Plus).size(16.))
                                                .text(if offline_pending {
                                                    t("oneclient.settings.accounts.offline.confirm")
                                                } else {
                                                    t("oneclient.settings.accounts.offline.confirm")
                                                }),
                                        ),
                                )
                                .into_element()
                        }))
                        .into_element()
                }
            })
            .into_element();

        let page = onboarding_page(
            onboarding_illustration(IconType::OnboardingAccount),
            content,
            onboarding_nav(
                Some(Route::OnboardingLanguage {}),
                Route::OnboardingBundlePicker {},
                has_account,
            ),
        );

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(page)
            .maybe_child(msa.popup())
    }
}

fn account_preview(account: &MinecraftAccount) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .spacing(24.)
        .child(
            rect()
                .horizontal()
                .spacing(12.)
                .cross_align(Alignment::Center)
                .child(
                    Avatar::new(account.id.to_string())
                        .width(Size::px(48.))
                        .height(Size::px(48.)),
                )
                .child(
                    rect()
                        .vertical()
                        .spacing(4.)
                        .child(
                            label()
                                .text(account.username.clone())
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(account.id.to_string())
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                ),
        )
        .into_element()
}

fn sign_in_card(
    pending: bool,
    error: Option<String>,
    on_add: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    rect()
        .vertical()
        .spacing(12.)
        .cross_align(Alignment::Start)
        .child(
            Button::new()
                .primary()
                .large()
                .enabled(!pending)
                .on_press(on_add)
                .child(Icon::new(IconType::Globe01).size(16.))
                .text(if pending {
                    t("oneclient.onboarding.account.signing_in")
                } else {
                    t("oneclient.onboarding.account.add")
                }),
        )
        .maybe_child(error.map(|message| {
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(6.)
                .child(
                    Icon::new(IconType::AlertTriangle)
                        .size(13.)
                        .color(colors::danger()),
                )
                .child(
                    label()
                        .text(message)
                        .font_size(text_size(12.))
                        .color(colors::danger()),
                )
                .into_element()
        }))
        .into_element()
}
