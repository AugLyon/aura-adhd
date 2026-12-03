use crate::auth::{self, use_auth, Auth};
use crate::components::*;
use crate::{api, Route};
use dioxus::prelude::*;
use shared::{AgeBand, LoginReq, RegisterReq};

// Public demo account for the "try it" button; created on first use.
const DEMO_EMAIL: &str = "demo@aura.app";
const DEMO_PASSWORD: &str = "aura-demo-2026";

#[component]
pub fn Login() -> Element {
    let auth = use_auth();
    let nav = navigator();
    let mut registering = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut show_password = use_signal(|| false);
    let mut alias = use_signal(String::new);
    let mut band = use_signal(|| None::<AgeBand>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    // Already logged in (restored session, or after submit): go home.
    use_effect(move || {
        if matches!(auth(), Auth::LoggedIn(_)) {
            nav.replace(Route::Home {});
        }
    });

    let submit = move |e: FormEvent| async move {
        e.prevent_default();
        if busy() {
            return;
        }
        error.set(None);
        let res = if registering() {
            let Some(age_band) = band() else {
                error.set(Some("Bạn chọn nhóm tuổi của bé nhé.".into()));
                return;
            };
            busy.set(true);
            api::register(&RegisterReq { email: email(), password: password(), display_alias: alias(), age_band }).await
        } else {
            busy.set(true);
            api::login(&LoginReq { email: email(), password: password() }).await
        };
        busy.set(false);
        match res {
            Ok(r) => auth::sign_in(auth, auth::from_resp(r)),
            Err(e) => error.set(Some(e.message)),
        }
    };

    let try_demo = move |_| async move {
        if busy() {
            return;
        }
        busy.set(true);
        error.set(None);
        let creds = LoginReq { email: DEMO_EMAIL.into(), password: DEMO_PASSWORD.into() };
        let res = match api::login(&creds).await {
            Err(e) if e.is_unauthorized() => {
                api::register(&RegisterReq { email: creds.email, password: creds.password, display_alias: "Nam".into(), age_band: AgeBand::Band3To5 }).await
            }
            other => other,
        };
        busy.set(false);
        match res {
            Ok(r) => auth::sign_in(auth, auth::from_resp(r)),
            Err(e) => error.set(Some(e.message)),
        }
    };

    rsx! {
        div { class: "screen",
            div { class: "screen-body auth",
                div { class: "auth-brand",
                    img { src: POBI_HAPPY, alt: "" }
                    span { "AURA" }
                }
                div { class: "auth-welcome",
                    h1 { if registering() { "Tạo tài khoản" } else { "Chào mừng trở lại" } }
                    p { if registering() { "Tạo tài khoản phụ huynh để Pobi đồng hành cùng bé mỗi ngày." } else { "Đăng nhập tài khoản phụ huynh để tiếp tục cùng bé và Pobi." } }
                }

                form { class: "auth-form", onsubmit: submit,
                    if registering() {
                        // NFR-SEC-02: a nickname and an age group, never the real name or exact age.
                        Field { label: "Biệt danh của bé", icon: ICON_HAPPY,
                            input { r#type: "text", placeholder: "Ví dụ: Bin (không cần tên thật)", value: "{alias}", autocomplete: "off",
                                maxlength: "30", oninput: move |e| alias.set(e.value()) }
                        }
                        div { class: "field",
                            span { class: "field-label", "Nhóm tuổi của bé" }
                            div { class: "chips age-band", role: "radiogroup",
                                for b in AgeBand::ALL {
                                    button { r#type: "button", role: "radio", "aria-checked": "{band() == Some(b)}",
                                        class: if band() == Some(b) { "chip active" } else { "chip" },
                                        onclick: move |_| band.set(Some(b)), "{b.label()}" }
                                }
                            }
                        }
                    }
                    Field { label: "Email", icon: ICON_MAIL,
                        input { r#type: "email", placeholder: "email@cuaban.com", value: "{email}", autocomplete: "email",
                            autocapitalize: "none", oninput: move |e| email.set(e.value()) }
                    }
                    Field { label: "Mật khẩu", icon: ICON_LOCK,
                        input { r#type: if show_password() { "text" } else { "password" }, placeholder: "Ít nhất 8 ký tự", value: "{password}",
                            autocomplete: if registering() { "new-password" } else { "current-password" },
                            oninput: move |e| password.set(e.value()) }
                        button { class: "field-action", r#type: "button",
                            "aria-label": if show_password() { "Ẩn mật khẩu" } else { "Hiện mật khẩu" },
                            onclick: move |_| show_password.toggle(),
                            Icon { src: if show_password() { ICON_EYE_OFF } else { ICON_EYE }, size: 21 }
                        }
                    }
                    if !registering() {
                        // shortcut: password reset is out of scope (see plan), the link only explains that
                        button { class: "link forgot", r#type: "button",
                            onclick: move |_| error.set(Some("Tính năng đặt lại mật khẩu sẽ có trong bản sau.".into())),
                            "Quên mật khẩu?"
                        }
                    }
                    if let Some(msg) = error() {
                        p { class: "form-error", role: "alert", "{msg}" }
                    }
                    button { class: "btn-primary block", r#type: "submit", disabled: busy(),
                        if busy() { "Đang xử lý..." } else if registering() { "Đăng ký" } else { "Đăng nhập" }
                    }
                    button { class: "link center", r#type: "button",
                        onclick: move |_| { registering.toggle(); error.set(None); },
                        if registering() { "Đã có tài khoản? Đăng nhập" } else { "Chưa có tài khoản? Đăng ký" }
                    }
                }

                div { class: "divider", span { "hoặc" } }
                button { class: "btn-outline block", disabled: busy(), onclick: try_demo, "Dùng thử tài khoản demo" }
                p { class: "center", "Trải nghiệm AURA với dữ liệu mẫu, không cần đăng ký." }
            }
        }
    }
}

#[component]
fn Field(label: String, icon: Asset, children: Element) -> Element {
    rsx! {
        label { class: "field",
            span { class: "field-label", "{label}" }
            span { class: "field-input",
                Icon { src: icon, size: 20 }
                {children}
            }
        }
    }
}
