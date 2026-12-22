use yp_host::upscalers::{UpscalerError, UpscalerKind, UpscalerProgress};
use yp_i18n::Strings;
use yp_state::{StateExt, UpscalerActivity, UpscalerState};
use yp_ui::prelude::*;
use yp_ui::{
    Button, ButtonSize, ButtonStyle, Callout, Card, Chip, ChipSize, ChipTone, IconName, IconSize,
    Label, LabelSize, ProgressBar, Severity, Spinner, TintColor,
};

use crate::page::row_divider;

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= MB {
        format!("{:.1} MB", bytes as f64 / MB)
    } else if bytes as f64 >= KB {
        format!("{:.0} KB", bytes as f64 / KB)
    } else {
        format!("{bytes} B")
    }
}

fn format_progress(progress: &UpscalerProgress) -> String {
    match progress.total_bytes.filter(|&total| total > 0) {
        Some(total) => {
            let pct = ((progress.total_downloaded as f64 / total as f64) * 100.0)
                .clamp(0.0, 100.0)
                .round() as u64;
            format!(
                "{} / {} · {pct}%",
                format_size(progress.total_downloaded),
                format_size(total)
            )
        }
        None => format_size(progress.total_downloaded),
    }
}

fn error_text(error: &UpscalerError, strings: &Strings) -> String {
    match error {
        UpscalerError::InUse { file } => strings.d3d12_upscaler_err_in_use(file),
        UpscalerError::HttpStatus { file, status } => {
            strings.d3d12_upscaler_err_http(file, i64::from(*status))
        }
        UpscalerError::InvalidPeHeader { file } => strings.d3d12_upscaler_err_invalid_pe(file),
        UpscalerError::Network { file, detail } => strings.d3d12_upscaler_err_network(file, detail),
        UpscalerError::Io { detail, .. } => strings.d3d12_upscaler_err_io(detail),
        UpscalerError::Cancelled => String::new(),
    }
}

fn kind_copy(kind: UpscalerKind, strings: &Strings) -> (&'static str, &'static str) {
    match kind {
        UpscalerKind::Dlss => (
            strings.d3d12_upscaler_dlss_title(),
            strings.d3d12_upscaler_dlss_desc(),
        ),
        UpscalerKind::Fsr => (
            strings.d3d12_upscaler_fsr_title(),
            strings.d3d12_upscaler_fsr_desc(),
        ),
    }
}

fn upscaler_row(state: &UpscalerState, window: &Window, cx: &App) -> AnyElement {
    let strings = cx.t();
    let sizes = window.sizes(cx);
    let kind = state.kind;
    let code = kind.code();
    let (title, description) = kind_copy(kind, strings);
    let upscalers = cx.stores().upscalers.clone();

    let status_chip = if state.installed {
        Chip::new(strings.d3d12_upscaler_installed())
            .tone(ChipTone::Success)
            .size(ChipSize::Small)
    } else {
        Chip::new(strings.d3d12_upscaler_not_installed())
            .tone(ChipTone::Muted)
            .size(ChipSize::Small)
    };

    let action: AnyElement = match &state.activity {
        UpscalerActivity::Idle if state.installed => {
            let remove_store = upscalers.clone();
            let selector = format!("upscaler-remove-{code}");
            div()
                .flex_none()
                .debug_selector(move || selector.clone())
                .child(
                    Button::new(format!("upscaler-remove-{code}"), strings.d3d12_upscaler_remove())
                        .style(ButtonStyle::Tinted(TintColor::Warning))
                        .size(ButtonSize::Compact)
                        .start_icon(IconName::DeleteOutline)
                        .on_click(move |_, _, cx| {
                            remove_store.update(cx, |store, cx| store.remove(kind, cx));
                        }),
                )
                .into_any_element()
        }
        UpscalerActivity::Idle => {
            let install_store = upscalers.clone();
            let selector = format!("upscaler-download-{code}");
            div()
                .flex_none()
                .debug_selector(move || selector.clone())
                .child(
                    Button::new(
                        format!("upscaler-download-{code}"),
                        strings.d3d12_upscaler_download(),
                    )
                    .style(ButtonStyle::Tinted(TintColor::Accent))
                    .size(ButtonSize::Compact)
                    .start_icon(IconName::DownloadOutlined)
                    .on_click(move |_, _, cx| {
                        install_store.update(cx, |store, cx| store.install(kind, cx));
                    }),
                )
                .into_any_element()
        }
        UpscalerActivity::Downloading(_) => {
            let cancel_store = upscalers.clone();
            let selector = format!("upscaler-cancel-{code}");
            div()
                .flex_none()
                .debug_selector(move || selector.clone())
                .child(
                    Button::new(format!("upscaler-cancel-{code}"), strings.cancel_button())
                        .style(ButtonStyle::Outlined)
                        .size(ButtonSize::Compact)
                        .on_click(move |_, _, cx| {
                            cancel_store.update(cx, |store, cx| store.cancel(kind, cx));
                        }),
                )
                .into_any_element()
        }
        UpscalerActivity::Removing => h_flex()
            .flex_none()
            .gap(sizes.spacing_sm)
            .child(Spinner::new().size(IconSize::Small))
            .child(
                Label::new(strings.d3d12_upscaler_removing())
                    .size(LabelSize::XSmall)
                    .color(Color::Muted),
            )
            .into_any_element(),
    };

    let mut column = v_flex().w_full().min_w_0().gap(sizes.spacing_sm).child(
        h_flex()
            .w_full()
            .min_w_0()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(sizes.spacing_md)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        h_flex()
                            .flex_wrap()
                            .items_center()
                            .gap(sizes.spacing_sm)
                            .child(Label::new(title).semibold())
                            .child(
                                div()
                                    .flex_none()
                                    .debug_selector(move || format!("upscaler-status-{code}"))
                                    .child(status_chip),
                            ),
                    )
                    .child(
                        Label::new(description)
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    ),
            )
            .child(action),
    );

    if let UpscalerActivity::Downloading(progress) = &state.activity {
        let bar = match progress.fraction() {
            Some(fraction) => ProgressBar::new(format!("upscaler-progress-{code}"), fraction, 1.0),
            None => ProgressBar::indeterminate(format!("upscaler-progress-{code}")),
        };
        let label = strings.d3d12_upscaler_downloading(progress.file_name, &format_progress(progress));
        column = column.child(
            v_flex()
                .w_full()
                .gap(px(4.))
                .debug_selector(move || format!("upscaler-downloading-{code}"))
                .child(bar)
                .child(
                    Label::new(label)
                        .size(LabelSize::XSmall)
                        .color(Color::Secondary)
                        .mono(),
                ),
        );
    }

    if let Some(error) = &state.error {
        let message = error_text(error, strings);
        if !message.is_empty() {
            column = column.child(
                Callout::new()
                    .id(SharedString::from(format!("upscaler-error-{code}")))
                    .severity(Severity::Error)
                    .icon(IconName::ErrorOutline)
                    .description(message),
            );
        }
    }

    column.into_any_element()
}

pub fn section(window: &Window, cx: &App) -> AnyElement {
    let strings = cx.t();
    let sizes = window.sizes(cx);
    let store = cx.stores().upscalers.read(cx);
    let dlss = store.state(UpscalerKind::Dlss).clone();
    let fsr = store.state(UpscalerKind::Fsr).clone();
    let restart_required = store.any_restart_required();

    let mut body = v_flex()
        .w_full()
        .min_w_0()
        .gap(sizes.spacing_md)
        .child(
            Label::new(strings.d3d12_upscalers_desc())
                .size(LabelSize::XSmall)
                .color(Color::Muted),
        );

    if restart_required {
        body = body.child(
            Callout::new()
                .id("upscaler-restart-notice")
                .severity(Severity::Warning)
                .icon(IconName::WarningAmberRounded)
                .description(strings.d3d12_upscaler_restart_notice()),
        );
    }

    body = body
        .child(upscaler_row(&dlss, window, cx))
        .child(row_divider(window, cx))
        .child(upscaler_row(&fsr, window, cx));

    div()
        .w_full()
        .min_w_0()
        .pt(sizes.spacing_sm)
        .debug_selector(|| "d3d12-upscalers-section".to_owned())
        .child(Card::new().title(strings.d3d12_upscalers_title()).child(body))
        .into_any_element()
}
