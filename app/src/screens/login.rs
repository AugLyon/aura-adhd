use crate::auth::{self, use_auth, Auth};
use crate::components::*;
use crate::{api, Route};
use dioxus::prelude::*;
use shared::{LoginReq, RegisterReq};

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
    let mut child_name = use_signal(String::new);
    let mut child_age = use_signal(String::new);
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
            let Ok(age) = child_age().trim().parse::<u8>() else {
                error.set(Some("Tuổi của bé cần là một số, ví dụ 5.".into()));
                return;
            };
            busy.set(true);
            api::register(&RegisterReq { email: email(), password: password(), child_name: child_name(), child_age: age }).await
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
                api::register(&RegisterReq { email: creds.email, password: creds.password, child_name: "Bé Nam".into(), child_age: 5 }).await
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
                        Field { label: "Tên của bé", icon: ICON_HAPPY,
                            input { r#type: "text", placeholder: "Ví dụ: Bé Nam", value: "{child_name}", autocomplete: "off",
                                oninput: move |e| child_name.set(e.value()) }
                        }
                        Field { label: "Tuổi của bé", icon: ICON_HAPPY,
                            input { r#type: "number", inputmode: "numeric", min: "1", max: "18", placeholder: "Ví dụ: 5", value: "{child_age}",
                                oninput: move |e| child_age.set(e.value()) }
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
