use std::sync::atomic::Ordering;
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindowRect,
    SM_CXSCREEN, SM_CYSCREEN,
};

use super::{
    CUSTOM_TABLES_STORE, RANDOM_STATE, RUNTIME_VARIABLES, SCREEN_COORD_VARIABLES, TEXT_VARIABLES,
    current_mouse_speed, current_system_volume_percent,
};
use crate::window_list::window_title;

fn is_script_or_code_block(trimmed: &str) -> bool {
    if trimmed.is_empty() {
        return false;
    }

    if trimmed.contains(';')
        || trimmed.contains('$')
        || trimmed.contains('|')
        || trimmed.contains('&')
        || trimmed.contains('"')
        || trimmed.contains('\'')
        || trimmed.contains('\n')
        || trimmed.contains('\r')
        || trimmed.contains('\\')
        || trimmed.contains('@')
    {
        return true;
    }

    for word in trimmed.split_whitespace() {
        let stripped = word.trim_matches(|c| c == '(' || c == ')' || c == '{' || c == '}');
        if stripped.starts_with('-')
            && stripped.len() > 1
            && stripped[1..].chars().next().map_or(false, |c| c.is_ascii_alphabetic())
        {
            return true;
        }
    }

    for word in trimmed.split_whitespace() {
        let lower = word.to_ascii_lowercase();
        let stripped = lower.trim_matches(|c| c == '(' || c == ')' || c == '{' || c == '}');
        if stripped.starts_with("start-")
            || stripped.starts_with("stop-")
            || stripped.starts_with("get-")
            || stripped.starts_with("set-")
            || stripped.starts_with("new-")
            || stripped.starts_with("remove-")
            || stripped.starts_with("invoke-")
            || stripped.starts_with("write-")
            || stripped.starts_with("wait-")
            || stripped.starts_with("convert-")
            || stripped.starts_with("out-")
            || stripped.starts_with("restart-")
            || stripped.starts_with("clear-")
            || stripped.starts_with("test-")
            || stripped.starts_with("enable-")
            || stripped.starts_with("disable-")
        {
            return true;
        }
    }

    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if words.len() >= 2 {
        let is_op = |w: &str| {
            matches!(
                w,
                "+" | "-" | "*" | "/" | "%" | "^" | "==" | "!=" | "<" | ">" | "<=" | ">=" | "," | "(" | ")" | "="
            )
        };
        for pair in words.windows(2) {
            if !is_op(pair[0]) && !is_op(pair[1]) {
                let w0_ends_op = pair[0].ends_with('+')
                    || pair[0].ends_with('-')
                    || pair[0].ends_with('*')
                    || pair[0].ends_with('/')
                    || pair[0].ends_with('(')
                    || pair[0].ends_with(',');
                let w1_starts_op = pair[1].starts_with('+')
                    || pair[1].starts_with('-')
                    || pair[1].starts_with('*')
                    || pair[1].starts_with('/')
                    || pair[1].starts_with(')')
                    || pair[1].starts_with(',');
                if !w0_ends_op && !w1_starts_op {
                    return true;
                }
            }
        }
    }

    false
}

pub fn interpolate_variables(text: &str) -> String {
    if !text.contains('{') {
        return text.to_owned();
    }
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            let mut var_name = String::new();
            let mut found_close = false;
            while let Some(&next_c) = chars.peek() {
                if next_c == '}' {
                    chars.next();
                    found_close = true;
                    break;
                } else {
                    var_name.push(chars.next().unwrap());
                }
            }

            if found_close {
                let var_trimmed = var_name.trim();
                let is_code_block = is_script_or_code_block(var_trimmed);

                let is_potential_math = !is_code_block
                    && !var_trimmed.is_empty()
                    && var_trimmed.chars().all(|c| {
                        c.is_ascii_alphanumeric()
                            || c == '_'
                            || c == '.'
                            || matches!(
                                c,
                                '+' | '-' | '*' | '/' | '%' | '^' | '(' | ')' | ',' | '<' | '>' | '=' | '!' | ' '
                            )
                    });

                if let Some(text_val) = resolve_text_variable_value(var_trimmed) {
                    result.push_str(&text_val);
                } else if is_potential_math {
                    use std::fmt::Write;
                    let val = evaluate_math_expression_f64(var_trimmed);
                    if val.fract() == 0.0 {
                        let _ = write!(result, "{}", val as i64);
                    } else {
                        let _ = write!(result, "{val}");
                    }
                } else {
                    result.push('{');
                    result.push_str(&var_name);
                    result.push('}');
                }
            } else {
                result.push('{');
                result.push_str(&var_name);
            }
        } else {
            result.push(c);
        }
    }

    result
}

pub(crate) fn evaluate_interpolated_math_expression(expr: &str) -> i32 {
    let trimmed = expr.trim();
    if !trimmed.contains('{') {
        return evaluate_math_expression(trimmed);
    }
    let interpolated = interpolate_variables(trimmed);
    evaluate_math_expression(&interpolated)
}

pub(crate) fn evaluate_math_expression(expr: &str) -> i32 {
    clamp_f64_to_i32(evaluate_math_expression_f64(expr))
}

pub(crate) fn clamp_f64_to_i32(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }

    value.round().clamp(i32::MIN as f64, i32::MAX as f64) as i32
}

pub(crate) fn evaluate_math_expression_f64(expr: &str) -> f64 {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    if !trimmed.contains('(') {
        if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
            if let Ok(val) = u64::from_str_radix(hex, 16) {
                return val as f64;
            }
        }
        if let Ok(val) = trimmed.parse::<f64>() {
            return val;
        }
    }

    let mut expr_str = trimmed.to_string();

    while let Some(open_idx) = expr_str.rfind('(') {
        let mut func_start_idx = open_idx;
        let bytes = expr_str.as_bytes();
        while func_start_idx > 0
            && (bytes[func_start_idx - 1].is_ascii_alphanumeric()
                || bytes[func_start_idx - 1] == b'_'
                || bytes[func_start_idx - 1] == b'.')
        {
            func_start_idx -= 1;
        }
        let raw_func_name = &expr_str[func_start_idx..open_idx];
        let func_name = if !raw_func_name.is_empty()
            && raw_func_name
                .chars()
                .next()
                .map_or(false, |c| c.is_ascii_alphabetic() || c == '_')
        {
            raw_func_name
        } else {
            func_start_idx = open_idx;
            ""
        };

        if let Some(close_offset) = expr_str[open_idx..].find(')') {
            let close_idx = open_idx + close_offset;
            let sub_expr = &expr_str[open_idx + 1..close_idx];
            if !func_name.is_empty() {
                let args = split_expression_arguments(sub_expr);
                let func_name_lower = func_name.to_ascii_lowercase();
                let replacement = match func_name_lower.as_str() {
                    "window.x" | "window_x" | "window.left" | "window_left" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| r.left as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.y" | "window_y" | "window.top" | "window_top" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| r.top as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.width" | "window_width" | "window.w" | "window_w" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| (r.right - r.left).max(0) as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.height" | "window_height" | "window.h" | "window_h" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| (r.bottom - r.top).max(0) as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.centerx" | "window_centerx" | "window.cx" | "window_cx" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| (r.left + (r.right - r.left) / 2) as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.centery" | "window_centery" | "window.cy" | "window_cy" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| (r.top + (r.bottom - r.top) / 2) as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.right" | "window_right" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| r.right as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.bottom" | "window_bottom" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_window_rect_for_target(target_arg)
                            .map(|r| r.bottom as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.client_x" | "window_client_x" | "window.client_left" | "window_client_left" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_client_rect_for_target(target_arg)
                            .map(|r| r.left as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.client_y" | "window_client_y" | "window.client_top" | "window_client_top" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_client_rect_for_target(target_arg)
                            .map(|r| r.top as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.client_w" | "window_client_w" | "window.client_width" | "window_client_width" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_client_rect_for_target(target_arg)
                            .map(|r| (r.right - r.left).max(0) as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.client_h" | "window_client_h" | "window.client_height" | "window_client_height" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let val = get_client_rect_for_target(target_arg)
                            .map(|r| (r.bottom - r.top).max(0) as f64)
                            .unwrap_or(0.0);
                        val.to_string()
                    }
                    "window.title" | "window_title" => {
                        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
                        let target = resolve_expression_window_target(target_arg);
                        let title = if target.is_empty() {
                            crate::window_list::find_window_handle(None)
                                .and_then(window_title)
                                .unwrap_or_default()
                        } else {
                            crate::window_list::find_window_handle(Some(&target))
                                .and_then(window_title)
                                .unwrap_or_default()
                        };
                        quote_expression_text(&title)
                    }
                    "substr" => quote_expression_text(&evaluate_substr_expression(&args)),
                    "charat" => quote_expression_text(&evaluate_char_at_expression(&args)),
                    "concat" => quote_expression_text(&evaluate_concat_expression(&args)),
                    "lower" => quote_expression_text(&evaluate_lower_expression(&args)),
                    "upper" => quote_expression_text(&evaluate_upper_expression(&args)),
                    "trim" => quote_expression_text(&evaluate_trim_expression(&args)),
                    "len" => evaluate_len_expression(&args).to_string(),
                    "table_nearest_dist" | "nearest_dist" => {
                        find_nearest_table_row(&args)
                            .map(|r| r.dist)
                            .unwrap_or(999999.0)
                            .to_string()
                    }
                    "table_nearest_x" => {
                        find_nearest_table_row(&args)
                            .map(|r| r.x)
                            .unwrap_or(0.0)
                            .to_string()
                    }
                    "table_nearest_y" => {
                        find_nearest_table_row(&args)
                            .map(|r| r.y)
                            .unwrap_or(0.0)
                            .to_string()
                    }
                    "table_nearest_z" => {
                        find_nearest_table_row(&args)
                            .map(|r| r.z)
                            .unwrap_or(0.0)
                            .to_string()
                    }
                    "table_nearest_name" | "nearest_name" => {
                        quote_expression_text(
                            &find_nearest_table_row(&args)
                                .map(|r| r.name)
                                .unwrap_or_default(),
                        )
                    }
                    "table_cell" => {
                        let val = get_table_cell(&args).unwrap_or_default();
                        if let Ok(num) = val.parse::<f64>() {
                            num.to_string()
                        } else {
                            quote_expression_text(&val)
                        }
                    }
                    "contains" => {
                        let left = args
                            .first()
                            .map(|arg| resolve_expression_argument_text(arg))
                            .unwrap_or_default();
                        let right = args
                            .get(1)
                            .map(|arg| resolve_expression_argument_text(arg))
                            .unwrap_or_default();
                        if left.contains(&right) { 1.0 } else { 0.0 }.to_string()
                    }
                    "random" => {
                        let resolved_args: Vec<f64> = args
                            .iter()
                            .map(|arg| evaluate_math_expression_f64(arg))
                            .collect();
                        let min_val =
                            clamp_f64_to_i32(resolved_args.first().copied().unwrap_or(0.0));
                        let max_val = clamp_f64_to_i32(
                            resolved_args.get(1).copied().unwrap_or(min_val as f64),
                        );
                        (get_pseudo_random(min_val, max_val) as f64).to_string()
                    }
                    _ => {
                        let resolved_args: Vec<f64> = args
                            .iter()
                            .map(|arg| evaluate_math_expression_f64(arg))
                            .collect();
                        let result_val = match func_name_lower.as_str() {
                            "clamp" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                let first_bound = resolved_args.get(1).copied().unwrap_or(0.0);
                                let second_bound =
                                    resolved_args.get(2).copied().unwrap_or(first_bound);
                                let min_bound = first_bound.min(second_bound);
                                let max_bound = first_bound.max(second_bound);
                                value.clamp(min_bound, max_bound)
                            }
                            "between" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                let first_bound = resolved_args.get(1).copied().unwrap_or(0.0);
                                let second_bound =
                                    resolved_args.get(2).copied().unwrap_or(first_bound);
                                let min_bound = first_bound.min(second_bound);
                                let max_bound = first_bound.max(second_bound);
                                if value >= min_bound && value <= max_bound {
                                    1.0
                                } else {
                                    0.0
                                }
                            }
                            "mod" => {
                                let dividend = resolved_args.first().copied().unwrap_or(0.0);
                                let divisor = resolved_args.get(1).copied().unwrap_or(0.0);
                                if divisor == 0.0 {
                                    0.0
                                } else {
                                    dividend % divisor
                                }
                            }
                            "div" => {
                                let dividend = resolved_args.first().copied().unwrap_or(0.0);
                                let divisor = resolved_args.get(1).copied().unwrap_or(0.0);
                                if divisor == 0.0 {
                                    0.0
                                } else {
                                    (dividend / divisor).trunc()
                                }
                            }
                            "min" => resolved_args
                                .first()
                                .copied()
                                .unwrap_or(0.0)
                                .min(resolved_args.get(1).copied().unwrap_or(0.0)),
                            "max" => resolved_args
                                .first()
                                .copied()
                                .unwrap_or(0.0)
                                .max(resolved_args.get(1).copied().unwrap_or(0.0)),
                            "abs" => resolved_args.first().copied().unwrap_or(0.0).abs(),
                            "atan" => resolved_args.first().copied().unwrap_or(0.0).atan(),
                            "ln" | "log" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                if value > 0.0 { value.ln() } else { 0.0 }
                            }
                            "log10" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                if value > 0.0 { value.log10() } else { 0.0 }
                            }
                            "exp" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                let exp = value.exp();
                                if exp.is_finite() { exp } else { 0.0 }
                            }
                            "atan2" => {
                                let y = resolved_args.first().copied().unwrap_or(0.0);
                                let x = resolved_args.get(1).copied().unwrap_or(0.0);
                                y.atan2(x)
                            }
                            "sin" => resolved_args.first().copied().unwrap_or(0.0).sin(),
                            "cos" => resolved_args.first().copied().unwrap_or(0.0).cos(),
                            "tan" => resolved_args.first().copied().unwrap_or(0.0).tan(),
                            "asin" => resolved_args.first().copied().unwrap_or(0.0).asin(),
                            "acos" => resolved_args.first().copied().unwrap_or(0.0).acos(),
                            "sinh" => resolved_args.first().copied().unwrap_or(0.0).sinh(),
                            "cosh" => resolved_args.first().copied().unwrap_or(0.0).cosh(),
                            "tanh" => resolved_args.first().copied().unwrap_or(0.0).tanh(),
                            "sqrt" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                if value < 0.0 { 0.0 } else { value.sqrt() }
                            }
                            "hypot" => {
                                match resolved_args.len() {
                                    0 => 0.0,
                                    1 => resolved_args[0].abs(),
                                    2 => resolved_args[0].hypot(resolved_args[1]),
                                    _ => {
                                        let mut sum_sq = 0.0;
                                        for arg in resolved_args {
                                            sum_sq += arg * arg;
                                        }
                                        sum_sq.sqrt()
                                    }
                                }
                            }
                            "distance" | "dist" => {
                                match resolved_args.len() {
                                    4 => {
                                        let dx = resolved_args[0] - resolved_args[2];
                                        let dy = resolved_args[1] - resolved_args[3];
                                        dx.hypot(dy)
                                    }
                                    6 => {
                                        let dx = resolved_args[0] - resolved_args[3];
                                        let dy = resolved_args[1] - resolved_args[4];
                                        let dz = resolved_args[2] - resolved_args[5];
                                        (dx * dx + dy * dy + dz * dz).sqrt()
                                    }
                                    _ => 0.0,
                                }
                            }
                            "pow" => {
                                let base = resolved_args.first().copied().unwrap_or(0.0);
                                let exponent = resolved_args.get(1).copied().unwrap_or(1.0);
                                let value = base.powf(exponent);
                                if value.is_finite() { value } else { 0.0 }
                            }
                            "round" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                let digits =
                                    clamp_f64_to_i32(resolved_args.get(1).copied().unwrap_or(0.0))
                                        .clamp(0, 9);
                                let factor = 10_f64.powi(digits);
                                if value.is_finite() {
                                    (value * factor).round() / factor
                                } else {
                                    0.0
                                }
                            }
                            "ceil" => resolved_args.first().copied().unwrap_or(0.0).ceil(),
                            "floor" => resolved_args.first().copied().unwrap_or(0.0).floor(),
                            "degrees" => resolved_args.first().copied().unwrap_or(0.0).to_degrees(),
                            "radians" => resolved_args.first().copied().unwrap_or(0.0).to_radians(),
                            "factorial" => {
                                let value =
                                    clamp_f64_to_i32(resolved_args.first().copied().unwrap_or(0.0));
                                if value < 0 {
                                    0.0
                                } else {
                                    factorial_u128(value as u64).min(i32::MAX as u128) as f64
                                }
                            }
                            "gcd" => {
                                let mut result = 0i64;
                                for arg in resolved_args {
                                    result = gcd_i64(result, clamp_f64_to_i32(arg) as i64);
                                }
                                result as f64
                            }
                            "lcm" => {
                                let mut iter = resolved_args.into_iter();
                                if let Some(first) = iter.next() {
                                    let mut result = clamp_f64_to_i32(first) as i64;
                                    for arg in iter {
                                        result = lcm_i64(result, clamp_f64_to_i32(arg) as i64);
                                    }
                                    result.min(i32::MAX as i64) as f64
                                } else {
                                    0.0
                                }
                            }
                            "isqrt" => {
                                let value = resolved_args.first().copied().unwrap_or(0.0);
                                if value < 0.0 {
                                    0.0
                                } else {
                                    value.sqrt().floor()
                                }
                            }
                            "comb" => {
                                let n =
                                    clamp_f64_to_i32(resolved_args.first().copied().unwrap_or(0.0));
                                let k =
                                    clamp_f64_to_i32(resolved_args.get(1).copied().unwrap_or(0.0));
                                if n < 0 || k < 0 {
                                    0.0
                                } else {
                                    combination_u128(n as u64, k as u64).min(i32::MAX as u128)
                                        as f64
                                }
                            }
                            "perm" => {
                                let n =
                                    clamp_f64_to_i32(resolved_args.first().copied().unwrap_or(0.0));
                                let k =
                                    clamp_f64_to_i32(resolved_args.get(1).copied().unwrap_or(0.0));
                                if n < 0 || k < 0 {
                                    0.0
                                } else {
                                    permutation_u128(n as u64, k as u64).min(i32::MAX as u128)
                                        as f64
                                }
                            }
                            "choice" => {
                                if resolved_args.is_empty() {
                                    0.0
                                } else {
                                    let idx = get_pseudo_random(0, (resolved_args.len() - 1) as i32)
                                        as usize;
                                    resolved_args.get(idx).copied().unwrap_or(0.0)
                                }
                            }
                            _ => 0.0,
                        };
                        result_val.to_string()
                    }
                };
                expr_str.replace_range(func_start_idx..=close_idx, &replacement);
            } else {
                let sub_value = evaluate_math_expression_f64(sub_expr);
                expr_str.replace_range(open_idx..=close_idx, &sub_value.to_string());
            }
        } else {
            expr_str.remove(open_idx);
        }
    }

    let expr = expr_str.trim();
    if expr.is_empty() {
        return 0.0;
    }

    if let Some((left, operator, right)) = split_top_level_comparison(expr) {
        return evaluate_comparison_expression(left, operator, right);
    }

    if let Some(hex) = expr.strip_prefix("0x").or_else(|| expr.strip_prefix("0X")) {
        if let Ok(val) = u64::from_str_radix(hex, 16) {
            return val as f64;
        }
    }

    if let Ok(val) = expr.parse::<f64>() {
        return val;
    }

    let mut tokens = Vec::new();
    let mut current_token = String::new();
    for c in expr.chars() {
        if c.is_whitespace() {
            if !current_token.is_empty() {
                tokens.push(std::mem::take(&mut current_token));
            }
        } else if matches!(c, '+' | '*' | '/' | '^') {
            if !current_token.is_empty() {
                tokens.push(std::mem::take(&mut current_token));
            }
            tokens.push(c.to_string());
        } else if c == '-' {
            let is_unary = current_token.is_empty()
                && (tokens.is_empty()
                    || matches!(
                        tokens.last().map(|s| s.as_str()),
                        Some("+") | Some("-") | Some("*") | Some("/") | Some("^")
                    ));
            if is_unary {
                current_token.push(c);
            } else {
                if !current_token.is_empty() {
                    tokens.push(std::mem::take(&mut current_token));
                }
                tokens.push(c.to_string());
            }
        } else {
            current_token.push(c);
        }
    }

    if !current_token.is_empty() {
        tokens.push(current_token);
    }

    if tokens.is_empty() {
        return 0.0;
    }

    let get_value = |token: &str| -> f64 {
        let normalized = token.trim();
        if normalized.eq_ignore_ascii_case("math.pi") {
            std::f64::consts::PI
        } else if normalized.eq_ignore_ascii_case("math.e") {
            std::f64::consts::E
        } else if let Some(hex) = normalized.strip_prefix("0x").or_else(|| normalized.strip_prefix("0X")) {
            u64::from_str_radix(hex, 16).map(|v| v as f64).unwrap_or(0.0)
        } else if let Ok(num) = normalized.parse::<f64>() {
            num
        } else if let Some(obj_val) = get_object_property_value(normalized) {
            obj_val as f64
        } else {
            let variable_name = resolve_variable_name(normalized);
            if let Some(&num) = RUNTIME_VARIABLES.lock().get(&variable_name) {
                num
            } else if let Some(text_val) = TEXT_VARIABLES.lock().get(&variable_name) {
                let trimmed_text = text_val.trim();
                if let Some(hex) = trimmed_text.strip_prefix("0x").or_else(|| trimmed_text.strip_prefix("0X")) {
                    u64::from_str_radix(hex, 16).map(|v| v as f64).unwrap_or(0.0)
                } else {
                    trimmed_text.parse::<f64>().unwrap_or(0.0)
                }
            } else {
                0.0
            }
        }
    };
    let mut values = Vec::new();
    let mut operators = Vec::new();
    for token in &tokens {
        if matches!(token.as_str(), "+" | "-" | "*" | "/" | "^") {
            while operators
                .last()
                .copied()
                .is_some_and(|stack_op| should_apply_operator_before(stack_op, token))
            {
                if let Some(stack_op) = operators.pop() {
                    apply_numeric_operator(&mut values, stack_op);
                }
            }
            operators.push(token.as_str());
        } else {
            values.push(get_value(token));
        }
    }

    if values.is_empty() {
        return 0.0;
    }

    while let Some(op) = operators.pop() {
        apply_numeric_operator(&mut values, op);
    }

    values.pop().unwrap_or(0.0)
}

pub(crate) fn resolve_text_variable_value(token: &str) -> Option<String> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(value) = evaluate_text_function_expression(trimmed) {
        return Some(value);
    }

    if let Some(text) = get_object_property_text_value(trimmed) {
        return Some(text);
    }

    if let Some(value) = get_object_property_value(trimmed) {
        return Some(value.to_string());
    }

    let variable_name = resolve_variable_name(trimmed);
    {
        let text_vars = TEXT_VARIABLES.lock();
        if let Some(val) = text_vars.get(&variable_name) {
            return Some(val.clone());
        }
    }

    let vars = RUNTIME_VARIABLES.lock();
    vars.get(&variable_name).map(|v| v.to_string())
}

pub(crate) fn resolve_variable_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.contains('{') {
        interpolate_variables(trimmed)
    } else {
        trimmed.to_string()
    }
}

pub(crate) fn is_builtin_property_name(token: &str) -> bool {
    let trimmed = token.trim();
    if let Some((obj, prop)) = trimmed.split_once('.') {
        let (obj, prop) = (obj.trim(), prop.trim());
        if obj.eq_ignore_ascii_case("system") {
            matches!(
                prop,
                p if p.eq_ignore_ascii_case("date")
                    || p.eq_ignore_ascii_case("time")
                    || p.eq_ignore_ascii_case("year")
                    || p.eq_ignore_ascii_case("month")
                    || p.eq_ignore_ascii_case("day")
                    || p.eq_ignore_ascii_case("hour")
                    || p.eq_ignore_ascii_case("minute")
                    || p.eq_ignore_ascii_case("second")
            )
        } else if obj.eq_ignore_ascii_case("mouse") {
            prop.eq_ignore_ascii_case("x")
                || prop.eq_ignore_ascii_case("y")
                || prop.eq_ignore_ascii_case("sensitivity")
        } else if obj.eq_ignore_ascii_case("screen") {
            prop.eq_ignore_ascii_case("width") || prop.eq_ignore_ascii_case("height")
        } else if obj.eq_ignore_ascii_case("volume") {
            prop.eq_ignore_ascii_case("level")
        } else if obj.eq_ignore_ascii_case("window") {
            prop.eq_ignore_ascii_case("title")
                || prop.eq_ignore_ascii_case("x")
                || prop.eq_ignore_ascii_case("y")
                || prop.eq_ignore_ascii_case("w")
                || prop.eq_ignore_ascii_case("h")
                || prop.eq_ignore_ascii_case("width")
                || prop.eq_ignore_ascii_case("height")
                || prop.eq_ignore_ascii_case("left")
                || prop.eq_ignore_ascii_case("top")
                || prop.eq_ignore_ascii_case("right")
                || prop.eq_ignore_ascii_case("bottom")
                || prop.eq_ignore_ascii_case("centerx")
                || prop.eq_ignore_ascii_case("centery")
                || prop.eq_ignore_ascii_case("cx")
                || prop.eq_ignore_ascii_case("cy")
                || prop.eq_ignore_ascii_case("client_x")
                || prop.eq_ignore_ascii_case("client_y")
                || prop.eq_ignore_ascii_case("client_width")
                || prop.eq_ignore_ascii_case("client_height")
                || prop.eq_ignore_ascii_case("client_w")
                || prop.eq_ignore_ascii_case("client_h")
                || prop.eq_ignore_ascii_case("client_left")
                || prop.eq_ignore_ascii_case("client_top")
        } else if obj.eq_ignore_ascii_case("clipboard") {
            prop.eq_ignore_ascii_case("text")
        } else if obj.eq_ignore_ascii_case("math") {
            prop.eq_ignore_ascii_case("pi") || prop.eq_ignore_ascii_case("e")
        } else {
            false
        }
    } else {
        false
    }
}

pub(crate) fn set_text_variable_value(target_var: &str, value: &str) {
    let target_name = resolve_variable_name(target_var);
    if target_name.is_empty() || is_builtin_property_name(&target_name) {
        return;
    }

    RUNTIME_VARIABLES.lock().remove(&target_name);
    SCREEN_COORD_VARIABLES.lock().remove(&target_name);
    let mut vars = TEXT_VARIABLES.lock();
    vars.insert(target_name, value.to_string());
}

pub(crate) fn set_variable_value(target_var: &str, value: f64) {
    set_variable_value_inner(target_var, value, false);
}

pub(crate) fn set_screen_coord_variable_value(target_var: &str, value: f64) {
    set_variable_value_inner(target_var, value, true);
}

fn set_variable_value_inner(target_var: &str, value: f64, is_screen_coord: bool) {
    let target_name = resolve_variable_name(target_var);
    if target_name.is_empty() || is_builtin_property_name(&target_name) {
        return;
    }

    if is_screen_coord {
        SCREEN_COORD_VARIABLES.lock().insert(target_name.clone());
    } else {
        SCREEN_COORD_VARIABLES.lock().remove(&target_name);
    }

    {
        let mut vars = RUNTIME_VARIABLES.lock();
        if let Some(existing) = vars.get_mut(&target_name) {
            if *existing == value {
                return;
            }
            *existing = value;
            drop(vars);
            TEXT_VARIABLES.lock().remove(&target_name);
            return;
        }
        vars.insert(target_name.clone(), value);
    }

    TEXT_VARIABLES.lock().remove(&target_name);
}

pub(crate) fn expr_explicitly_converts_screen_to_client(x_expr: &str, y_expr: &str) -> bool {
    let has_manual_offset = |expr: &str| {
        if !expr.contains('-') {
            return false;
        }
        let lower = expr.to_ascii_lowercase();
        lower.contains("window.") || lower.contains("client")
    };
    has_manual_offset(x_expr) || has_manual_offset(y_expr)
}

pub(crate) fn expr_references_screen_coord_var(
    expr: &str,
    screen_vars: &std::collections::HashSet<String>,
) -> bool {
    let mut chars = expr.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '{' {
            continue;
        }
        let mut inner = String::new();
        let mut closed = false;
        while let Some(&next_c) = chars.peek() {
            chars.next();
            if next_c == '}' {
                closed = true;
                break;
            }
            inner.push(next_c);
        }
        if !closed {
            break;
        }
        for token in inner.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '.') {
            if token.is_empty() || token.chars().all(|ch| ch.is_ascii_digit() || ch == '.') {
                continue;
            }
            let lower = token.to_ascii_lowercase();
            if matches!(
                lower.as_str(),
                "mouse.x"
                    | "mouse.y"
                    | "window.x"
                    | "window.y"
                    | "window.left"
                    | "window.top"
                    | "window.right"
                    | "window.bottom"
                    | "window.centerx"
                    | "window.centery"
                    | "window.cx"
                    | "window.cy"
            ) || screen_vars.contains(token)
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn smart_set_variable_from_expression(target_var: &str, expr_raw: &str) {
    let target_trimmed = target_var.trim();
    if target_trimmed.is_empty() {
        return;
    }

    let expr_trimmed = expr_raw.trim();
    if let Some(literal) = expr_trimmed
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            expr_trimmed
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
    {
        set_text_variable_value(target_trimmed, literal);
        return;
    }
    if let Some(chosen) = resolve_choice_expression_value(expr_trimmed) {
        if let Ok(val) = chosen.parse::<f64>() {
            set_variable_value(target_trimmed, val);
            TEXT_VARIABLES.lock().remove(target_trimmed);
        } else {
            set_text_variable_value(target_trimmed, &chosen);
            RUNTIME_VARIABLES.lock().remove(target_trimmed);
        }
        return;
    }
    if !expr_trimmed.contains('{') {
        if let Ok(val) = expr_trimmed.parse::<f64>() {
            set_variable_value(target_trimmed, val);
            TEXT_VARIABLES.lock().remove(target_trimmed);
        } else if let Some(text_val) = evaluate_text_function_expression(expr_trimmed) {
            set_text_variable_value(target_trimmed, &text_val);
            RUNTIME_VARIABLES.lock().remove(target_trimmed);
        } else if looks_like_math_expression_text(expr_trimmed) {
            let val = evaluate_math_expression_f64(expr_trimmed);
            set_variable_value(target_trimmed, val);
            TEXT_VARIABLES.lock().remove(target_trimmed);
        } else {
            set_text_variable_value(target_trimmed, expr_trimmed);
            RUNTIME_VARIABLES.lock().remove(target_trimmed);
        }
    } else {
        let keep_screen_coord = expr_references_screen_coord_var(
            expr_trimmed,
            &SCREEN_COORD_VARIABLES.lock(),
        ) && !expr_explicitly_converts_screen_to_client(expr_trimmed, "");
        let interpolated = interpolate_variables(expr_trimmed);
        if let Ok(val) = interpolated.parse::<f64>() {
            set_variable_value_inner(target_trimmed, val, keep_screen_coord);
            TEXT_VARIABLES.lock().remove(target_trimmed);
        } else if let Some(text_val) = evaluate_text_function_expression(&interpolated) {
            set_text_variable_value(target_trimmed, &text_val);
            RUNTIME_VARIABLES.lock().remove(target_trimmed);
        } else if looks_like_math_expression_text(&interpolated) {
            let val = evaluate_math_expression_f64(&interpolated);
            set_variable_value_inner(target_trimmed, val, keep_screen_coord);
            TEXT_VARIABLES.lock().remove(target_trimmed);
        } else {
            set_text_variable_value(target_trimmed, &interpolated);
            RUNTIME_VARIABLES.lock().remove(target_trimmed);
        }
    }
}

pub(crate) fn looks_like_math_expression_text(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    text.chars().any(|c| "+-*/^()".contains(c))
        || text.contains("==")
        || text.contains("!=")
        || text.contains(">=")
        || text.contains("<=")
        || text.contains('>')
        || text.contains('<')
        || lower == "math.pi"
        || lower == "math.e"
        || lower.contains("len(")
        || lower.contains("substr(")
        || lower.contains("charat(")
        || lower.contains("contains(")
        || lower.contains("concat(")
        || lower.contains("lower(")
        || lower.contains("upper(")
        || lower.contains("trim(")
        || lower.contains("mod(")
        || lower.contains("div(")
        || lower.contains("clamp(")
        || lower.contains("between(")
        || lower.contains("random(")
        || lower.contains("choice(")
        || lower.contains("min(")
        || lower.contains("max(")
        || lower.contains("abs(")
        || lower.contains("atan(")
        || lower.contains("atan2(")
        || lower.contains("ln(")
        || lower.contains("log(")
        || lower.contains("log10(")
        || lower.contains("exp(")
        || lower.contains("sin(")
        || lower.contains("cos(")
        || lower.contains("tan(")
        || lower.contains("asin(")
        || lower.contains("acos(")
        || lower.contains("sinh(")
        || lower.contains("cosh(")
        || lower.contains("tanh(")
        || lower.contains("sqrt(")
        || lower.contains("pow(")
        || lower.contains("round(")
        || lower.contains("ceil(")
        || lower.contains("floor(")
        || lower.contains("degrees(")
        || lower.contains("radians(")
        || lower.contains("factorial(")
        || lower.contains("gcd(")
        || lower.contains("lcm(")
        || lower.contains("isqrt(")
        || lower.contains("comb(")
        || lower.contains("perm(")
        || lower.contains(".tonumber")
        || lower.contains("table_")
        || lower.contains("nearest_")
}

pub(crate) fn resolve_choice_expression_value(expr: &str) -> Option<String> {
    let trimmed = expr.trim();
    let inner = trimmed.strip_prefix("choice(")?.strip_suffix(')')?.trim();
    let args = split_expression_arguments(inner);
    if args.is_empty() {
        return None;
    }

    let idx = get_pseudo_random(0, (args.len() - 1) as i32) as usize;
    let chosen = args.get(idx)?.trim();
    if chosen.is_empty() {
        return None;
    }

    let interpolated = interpolate_variables(chosen);
    let resolved = interpolated.trim();
    if resolved.is_empty() {
        return Some(String::new());
    }

    if let Some(text_val) = evaluate_text_function_expression(resolved) {
        Some(text_val)
    } else if looks_like_math_expression_text(resolved) {
        Some(evaluate_math_expression_f64(resolved).to_string())
    } else {
        Some(resolved.to_string())
    }
}

pub(crate) fn resolve_expression_argument_text(arg: &str) -> String {
    let trimmed = arg.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    if let Some(unquoted) = trimmed
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
    {
        return unquoted.to_string();
    }

    if let Some(value) = resolve_text_variable_value(trimmed) {
        return value;
    }

    if let Some(value) = get_object_property_value(trimmed) {
        return value.to_string();
    }

    if trimmed.parse::<f64>().is_ok() || looks_like_math_expression_text(trimmed) {
        let value = evaluate_math_expression_f64(trimmed);
        if value.fract() == 0.0 {
            return (value as i64).to_string();
        }
        return value.to_string();
    }

    interpolate_variables(trimmed)
}

fn evaluate_text_function_expression(expr: &str) -> Option<String> {
    let (func_name, args) = parse_expression_function_call(expr)?;
    if func_name.eq_ignore_ascii_case("substr") {
        Some(evaluate_substr_expression(&args))
    } else if func_name.eq_ignore_ascii_case("charat") {
        Some(evaluate_char_at_expression(&args))
    } else if func_name.eq_ignore_ascii_case("concat") {
        Some(evaluate_concat_expression(&args))
    } else if func_name.eq_ignore_ascii_case("lower") {
        Some(evaluate_lower_expression(&args))
    } else if func_name.eq_ignore_ascii_case("upper") {
        Some(evaluate_upper_expression(&args))
    } else if func_name.eq_ignore_ascii_case("trim") {
        Some(evaluate_trim_expression(&args))
    } else if func_name.eq_ignore_ascii_case("table_nearest_name")
        || func_name.eq_ignore_ascii_case("nearest_name")
    {
        Some(
            find_nearest_table_row(&args)
                .map(|r| r.name)
                .unwrap_or_default(),
        )
    } else if func_name.eq_ignore_ascii_case("table_cell") {
        get_table_cell(&args)
    } else if func_name.eq_ignore_ascii_case("window.title")
        || func_name.eq_ignore_ascii_case("window_title")
    {
        let target_arg = args.first().map(|s| s.as_str()).unwrap_or("");
        let target = resolve_expression_window_target(target_arg);
        let title = if target.is_empty() {
            crate::window_list::find_window_handle(None)
                .and_then(window_title)
                .unwrap_or_default()
        } else {
            crate::window_list::find_window_handle(Some(&target))
                .and_then(window_title)
                .unwrap_or_default()
        };
        Some(title)
    } else {
        None
    }
}

fn parse_expression_function_call(expr: &str) -> Option<(&str, Vec<String>)> {
    let trimmed = expr.trim();
    let open_idx = trimmed.find('(')?;
    let func_name = trimmed[..open_idx].trim();
    let inner = trimmed[open_idx + 1..].strip_suffix(')')?;
    if func_name.is_empty()
        || !func_name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.')
        || !func_name
            .chars()
            .next()
            .map_or(false, |c| c.is_ascii_alphabetic() || c == '_')
    {
        return None;
    }
    Some((func_name, split_expression_arguments(inner)))
}

fn evaluate_substr_expression(args: &[String]) -> String {
    let source = args
        .first()
        .map(|arg| resolve_expression_argument_text(arg))
        .unwrap_or_default();
    let start = args
        .get(1)
        .map(|arg| clamp_f64_to_i32(evaluate_math_expression_f64(arg)).max(0) as usize)
        .unwrap_or(0);
    let len = args
        .get(2)
        .map(|arg| clamp_f64_to_i32(evaluate_math_expression_f64(arg)).max(0) as usize);

    match len {
        Some(len) => source.chars().skip(start).take(len).collect(),
        None => source.chars().skip(start).collect(),
    }
}

fn evaluate_char_at_expression(args: &[String]) -> String {
    let source = args
        .first()
        .map(|arg| resolve_expression_argument_text(arg))
        .unwrap_or_default();
    let index = args
        .get(1)
        .map(|arg| clamp_f64_to_i32(evaluate_math_expression_f64(arg)))
        .unwrap_or(-1);
    if index < 0 {
        return String::new();
    }
    source
        .chars()
        .nth(index as usize)
        .map(String::from)
        .unwrap_or_default()
}

fn evaluate_concat_expression(args: &[String]) -> String {
    args.iter()
        .map(|arg| resolve_expression_argument_text(arg))
        .collect::<Vec<_>>()
        .join("")
}

fn evaluate_lower_expression(args: &[String]) -> String {
    args.first()
        .map(|arg| resolve_expression_argument_text(arg).to_lowercase())
        .unwrap_or_default()
}

fn evaluate_upper_expression(args: &[String]) -> String {
    args.first()
        .map(|arg| resolve_expression_argument_text(arg).to_uppercase())
        .unwrap_or_default()
}

fn evaluate_trim_expression(args: &[String]) -> String {
    args.first()
        .map(|arg| resolve_expression_argument_text(arg).trim().to_string())
        .unwrap_or_default()
}

fn evaluate_len_expression(args: &[String]) -> usize {
    args.first()
        .map(|arg| resolve_expression_argument_text(arg).chars().count())
        .unwrap_or(0)
}

pub(crate) fn resolve_expression_window_target(arg: &str) -> String {
    let trimmed = arg.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some(unquoted) = trimmed
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|v| v.strip_suffix('\''))
        })
    {
        return interpolate_variables(unquoted);
    }
    let interpolated = interpolate_variables(trimmed);
    if interpolated == trimmed {
        let text_vars = TEXT_VARIABLES.lock();
        if let Some(val) = text_vars.get(trimmed) {
            return val.clone();
        }
    }
    interpolated
}

pub(crate) fn get_window_rect_for_target(arg: &str) -> Option<RECT> {
    let target = resolve_expression_window_target(arg);
    let hwnd = if target.is_empty() {
        crate::window_list::find_window_handle(None)?
    } else {
        crate::window_list::find_window_handle(Some(&target))?
    };
    let mut rect = RECT::default();
    unsafe {
        if GetWindowRect(hwnd, &mut rect).is_ok() {
            Some(rect)
        } else {
            None
        }
    }
}

pub(crate) fn get_client_rect_for_target(arg: &str) -> Option<RECT> {
    let target = resolve_expression_window_target(arg);
    let hwnd = if target.is_empty() {
        crate::window_list::find_window_handle(None)?
    } else {
        crate::window_list::find_window_handle(Some(&target))?
    };
    let mut client = RECT::default();
    let mut origin = POINT { x: 0, y: 0 };
    unsafe {
        if GetClientRect(hwnd, &mut client).is_ok() && ClientToScreen(hwnd, &mut origin).as_bool()
        {
            Some(RECT {
                left: origin.x + client.left,
                top: origin.y + client.top,
                right: origin.x + client.right,
                bottom: origin.y + client.bottom,
            })
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
struct NearestTableRowResult {
    name: String,
    dist: f64,
    x: f64,
    y: f64,
    z: f64,
}

fn find_nearest_table_row(args: &[String]) -> Option<NearestTableRowResult> {
    if args.len() < 3 {
        return None;
    }
    let table_name = resolve_expression_argument_text(&args[0]);
    let px = evaluate_math_expression_f64(&args[1]);
    let py = evaluate_math_expression_f64(&args[2]);
    let pz = if args.len() >= 4 {
        Some(evaluate_math_expression_f64(&args[3]))
    } else {
        None
    };

    let tables = CUSTOM_TABLES_STORE.lock();
    let table = tables
        .iter()
        .find(|t| t.name.trim().eq_ignore_ascii_case(table_name.trim()))?;

    let mut x_col = None;
    let mut y_col = None;
    let mut z_col = None;

    for (idx, col) in table.columns.iter().enumerate() {
        let lower = col.trim().to_ascii_lowercase();
        if lower == "x" {
            x_col = Some(idx);
        } else if lower == "y" {
            y_col = Some(idx);
        } else if lower == "z" {
            z_col = Some(idx);
        }
    }

    let x_idx = x_col.unwrap_or(0);
    let y_idx = y_col.unwrap_or(1);
    let z_idx = z_col.unwrap_or(2);

    let mut min_dist = f64::MAX;
    let mut best_result: Option<NearestTableRowResult> = None;

    for row in &table.rows {
        if !row.enabled {
            continue;
        }
        let rx: f64 = row
            .values
            .get(x_idx)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0.0);
        let ry: f64 = row
            .values
            .get(y_idx)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0.0);
        let rz: f64 = row
            .values
            .get(z_idx)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0.0);

        let d = if let Some(pz_val) = pz {
            let dx = px - rx;
            let dy = py - ry;
            let dz = pz_val - rz;
            (dx * dx + dy * dy + dz * dz).sqrt()
        } else {
            let dx = px - rx;
            let dy = py - ry;
            dx.hypot(dy)
        };

        if d < min_dist {
            min_dist = d;
            best_result = Some(NearestTableRowResult {
                name: row.name.clone(),
                dist: d,
                x: rx,
                y: ry,
                z: rz,
            });
        }
    }

    if let Some(ref res) = best_result {
        let mut run_vars = RUNTIME_VARIABLES.lock();
        run_vars.insert("nearest_dist".to_string(), res.dist);
        run_vars.insert("nearest_x".to_string(), res.x);
        run_vars.insert("nearest_y".to_string(), res.y);
        run_vars.insert("nearest_z".to_string(), res.z);

        let mut text_vars = TEXT_VARIABLES.lock();
        text_vars.insert("nearest_name".to_string(), res.name.clone());
    }

    best_result
}

fn get_table_cell(args: &[String]) -> Option<String> {
    if args.len() < 3 {
        return None;
    }
    let table_name = resolve_expression_argument_text(&args[0]);
    let row_ident = resolve_expression_argument_text(&args[1]);
    let col_ident = resolve_expression_argument_text(&args[2]);

    let tables = CUSTOM_TABLES_STORE.lock();
    let table = tables
        .iter()
        .find(|t| t.name.trim().eq_ignore_ascii_case(table_name.trim()))?;

    let row = table.rows.iter().find(|r| {
        r.name.trim().eq_ignore_ascii_case(row_ident.trim())
            || if let Ok(idx) = row_ident.trim().parse::<usize>() {
                idx > 0 && r.id as usize == idx
            } else {
                false
            }
    })?;

    let col_idx = table
        .columns
        .iter()
        .position(|c| c.trim().eq_ignore_ascii_case(col_ident.trim()))
        .or_else(|| col_ident.trim().parse::<usize>().ok())?;

    row.values.get(col_idx).cloned()
}

fn quote_expression_text(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

#[derive(Debug, Clone, PartialEq)]
enum ComparisonOperand {
    Number(f64),
    Text(String),
}

fn split_top_level_comparison<'a>(expr: &'a str) -> Option<(&'a str, &'static str, &'a str)> {
    let chars: Vec<(usize, char)> = expr.char_indices().collect();
    let mut paren_depth = 0i32;
    let mut brace_depth = 0i32;
    let mut quote_char: Option<char> = None;
    let mut idx = 0usize;

    while idx < chars.len() {
        let (byte_idx, ch) = chars[idx];
        if let Some(active_quote) = quote_char {
            if ch == active_quote {
                quote_char = None;
            }
            idx += 1;
            continue;
        }

        match ch {
            '"' | '\'' => {
                quote_char = Some(ch);
                idx += 1;
                continue;
            }
            '(' => paren_depth += 1,
            ')' => paren_depth = (paren_depth - 1).max(0),
            '{' => brace_depth += 1,
            '}' => brace_depth = (brace_depth - 1).max(0),
            _ => {}
        }

        if paren_depth == 0 && brace_depth == 0 {
            if let Some((next_byte_idx, next_ch)) = chars.get(idx + 1).copied() {
                let operator = match (ch, next_ch) {
                    ('=', '=') => Some("=="),
                    ('!', '=') => Some("!="),
                    ('>', '=') => Some(">="),
                    ('<', '=') => Some("<="),
                    _ => None,
                };
                if let Some(operator) = operator {
                    let left = expr[..byte_idx].trim();
                    let right = expr[next_byte_idx + next_ch.len_utf8()..].trim();
                    if !left.is_empty() && !right.is_empty() {
                        return Some((left, operator, right));
                    }
                }
            }

            let operator = match ch {
                '>' => Some(">"),
                '<' => Some("<"),
                _ => None,
            };
            if let Some(operator) = operator {
                let left = expr[..byte_idx].trim();
                let right = expr[byte_idx + ch.len_utf8()..].trim();
                if !left.is_empty() && !right.is_empty() {
                    return Some((left, operator, right));
                }
            }
        }

        idx += 1;
    }

    None
}

fn resolve_comparison_operand(expr: &str) -> ComparisonOperand {
    let trimmed = expr.trim();
    if let Some(unquoted) = trimmed
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            trimmed
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
    {
        return ComparisonOperand::Text(unquoted.to_string());
    }

    if let Some(text_value) = evaluate_text_function_expression(trimmed) {
        return ComparisonOperand::Text(text_value);
    }

    if let Some(text_value) = get_object_property_text_value(trimmed) {
        return ComparisonOperand::Text(text_value);
    }

    let variable_name = resolve_variable_name(trimmed);
    {
        let text_vars = TEXT_VARIABLES.lock();
        if let Some(text_value) = text_vars.get(&variable_name) {
            return ComparisonOperand::Text(text_value.clone());
        }
    }

    if trimmed.parse::<f64>().is_ok() || looks_like_math_expression_text(trimmed) {
        return ComparisonOperand::Number(evaluate_math_expression_f64(trimmed));
    }

    if get_object_property_value(trimmed).is_some() {
        return ComparisonOperand::Number(evaluate_math_expression_f64(trimmed));
    }

    {
        let vars = RUNTIME_VARIABLES.lock();
        if let Some(value) = vars.get(&variable_name) {
            return ComparisonOperand::Number(*value);
        }
    }

    ComparisonOperand::Text(interpolate_variables(trimmed))
}

fn numeric_truth(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

fn nearly_equal(left: f64, right: f64) -> bool {
    (left - right).abs() <= 0.000_000_1
}

fn format_expression_number(value: f64) -> String {
    if value.fract() == 0.0 {
        (value as i64).to_string()
    } else {
        value.to_string()
    }
}

fn evaluate_comparison_expression(left: &str, operator: &str, right: &str) -> f64 {
    let left_operand = resolve_comparison_operand(left);
    let right_operand = resolve_comparison_operand(right);
    match (left_operand, right_operand) {
        (ComparisonOperand::Number(left), ComparisonOperand::Number(right)) => match operator {
            "==" => numeric_truth(nearly_equal(left, right)),
            "!=" => numeric_truth(!nearly_equal(left, right)),
            ">" => numeric_truth(left > right),
            "<" => numeric_truth(left < right),
            ">=" => numeric_truth(left > right || nearly_equal(left, right)),
            "<=" => numeric_truth(left < right || nearly_equal(left, right)),
            _ => 0.0,
        },
        (ComparisonOperand::Text(left), ComparisonOperand::Text(right)) => match operator {
            "==" => numeric_truth(left == right),
            "!=" => numeric_truth(left != right),
            ">" => numeric_truth(left > right),
            "<" => numeric_truth(left < right),
            ">=" => numeric_truth(left >= right),
            "<=" => numeric_truth(left <= right),
            _ => 0.0,
        },
        (ComparisonOperand::Number(left), ComparisonOperand::Text(right)) => {
            if let Ok(parsed) = right.parse::<f64>() {
                match operator {
                    "==" => numeric_truth(nearly_equal(left, parsed)),
                    "!=" => numeric_truth(!nearly_equal(left, parsed)),
                    ">" => numeric_truth(left > parsed),
                    "<" => numeric_truth(left < parsed),
                    ">=" => numeric_truth(left > parsed || nearly_equal(left, parsed)),
                    "<=" => numeric_truth(left < parsed || nearly_equal(left, parsed)),
                    _ => 0.0,
                }
            } else {
                let left_text = format_expression_number(left);
                match operator {
                    "==" => numeric_truth(left_text == right),
                    "!=" => numeric_truth(left_text != right),
                    ">" => numeric_truth(left_text > right),
                    "<" => numeric_truth(left_text < right),
                    ">=" => numeric_truth(left_text >= right),
                    "<=" => numeric_truth(left_text <= right),
                    _ => 0.0,
                }
            }
        }
        (ComparisonOperand::Text(left), ComparisonOperand::Number(right)) => {
            if let Ok(parsed) = left.parse::<f64>() {
                match operator {
                    "==" => numeric_truth(nearly_equal(parsed, right)),
                    "!=" => numeric_truth(!nearly_equal(parsed, right)),
                    ">" => numeric_truth(parsed > right),
                    "<" => numeric_truth(parsed < right),
                    ">=" => numeric_truth(parsed > right || nearly_equal(parsed, right)),
                    "<=" => numeric_truth(parsed < right || nearly_equal(parsed, right)),
                    _ => 0.0,
                }
            } else {
                let right_text = format_expression_number(right);
                match operator {
                    "==" => numeric_truth(left == right_text),
                    "!=" => numeric_truth(left != right_text),
                    ">" => numeric_truth(left > right_text),
                    "<" => numeric_truth(left < right_text),
                    ">=" => numeric_truth(left >= right_text),
                    "<=" => numeric_truth(left <= right_text),
                    _ => 0.0,
                }
            }
        }
    }
}

fn operator_precedence(op: &str) -> u8 {
    match op {
        "+" | "-" => 1,
        "*" | "/" => 2,
        "^" => 3,
        _ => 0,
    }
}

fn should_apply_operator_before(stack_op: &str, incoming_op: &str) -> bool {
    let stack_prec = operator_precedence(stack_op);
    let incoming_prec = operator_precedence(incoming_op);
    stack_prec > incoming_prec || (stack_prec == incoming_prec && incoming_op != "^")
}

fn apply_numeric_operator(values: &mut Vec<f64>, op: &str) {
    let right = values.pop().unwrap_or(0.0);
    let left = values.pop().unwrap_or(0.0);
    let result = match op {
        "+" => left + right,
        "-" => left - right,
        "*" => left * right,
        "/" => {
            if right == 0.0 {
                0.0
            } else {
                left / right
            }
        }
        "^" => {
            let value = left.powf(right);
            if value.is_finite() { value } else { 0.0 }
        }
        _ => 0.0,
    };
    values.push(result);
}

fn split_expression_arguments(expr: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut paren_depth = 0i32;
    let mut brace_depth = 0i32;
    let mut quote_char: Option<char> = None;

    for ch in expr.chars() {
        if let Some(active_quote) = quote_char {
            if ch == active_quote {
                quote_char = None;
            }
            current.push(ch);
            continue;
        }

        match ch {
            '"' | '\'' => {
                quote_char = Some(ch);
                current.push(ch);
            }
            ',' if paren_depth == 0 && brace_depth == 0 => {
                let trimmed = current.trim();
                if !trimmed.is_empty() {
                    args.push(trimmed.to_string());
                }
                current.clear();
            }
            '(' => {
                paren_depth += 1;
                current.push(ch);
            }
            ')' => {
                paren_depth = (paren_depth - 1).max(0);
                current.push(ch);
            }
            '{' => {
                brace_depth += 1;
                current.push(ch);
            }
            '}' => {
                brace_depth = (brace_depth - 1).max(0);
                current.push(ch);
            }
            _ => current.push(ch),
        }
    }

    let trimmed = current.trim();
    if !trimmed.is_empty() {
        args.push(trimmed.to_string());
    }

    args
}

fn get_pseudo_random(min: i32, max: i32) -> i32 {
    if min >= max {
        return min;
    }

    let range = (i64::from(max) - i64::from(min) + 1).max(1) as u64;
    let mut state = RANDOM_STATE.load(Ordering::Relaxed);
    loop {
        let mut next = state;
        next ^= next >> 12;
        next ^= next << 25;
        next ^= next >> 27;
        next = next.wrapping_mul(2685821657736338717);
        match RANDOM_STATE.compare_exchange_weak(state, next, Ordering::Relaxed, Ordering::Relaxed)
        {
            Ok(_) => return min + (next % range) as i32,
            Err(observed) => state = observed,
        }
    }
}

fn get_object_property_value(token: &str) -> Option<i32> {
    let (obj_raw, prop_raw) = token.split_once('.')?;
    let obj_name_raw = obj_raw.trim();
    let prop_name = prop_raw.trim();

    if obj_name_raw.eq_ignore_ascii_case("screen") {
        if prop_name.eq_ignore_ascii_case("width") {
            return Some(unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(0));
        } else if prop_name.eq_ignore_ascii_case("height") {
            return Some(unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(0));
        }
        return None;
    }

    if obj_name_raw.eq_ignore_ascii_case("mouse") {
        let mut point = POINT::default();
        unsafe {
            if GetCursorPos(&mut point).is_err() {
                return Some(0);
            }
        }

        if prop_name.eq_ignore_ascii_case("x") {
            return Some(point.x);
        } else if prop_name.eq_ignore_ascii_case("y") {
            return Some(point.y);
        } else if prop_name.eq_ignore_ascii_case("sensitivity") {
            return current_mouse_speed().ok().map(|speed| speed as i32);
        }
        return None;
    }

    if obj_name_raw.eq_ignore_ascii_case("volume") {
        if prop_name.eq_ignore_ascii_case("level") {
            return current_system_volume_percent();
        }
        return None;
    }

    if obj_name_raw.eq_ignore_ascii_case("system") {
        use chrono::{Datelike, Timelike};
        let now = chrono::Local::now();
        if prop_name.eq_ignore_ascii_case("year") {
            return Some(now.year() as i32);
        } else if prop_name.eq_ignore_ascii_case("month") {
            return Some(now.month() as i32);
        } else if prop_name.eq_ignore_ascii_case("day") {
            return Some(now.day() as i32);
        } else if prop_name.eq_ignore_ascii_case("hour") {
            return Some(now.hour() as i32);
        } else if prop_name.eq_ignore_ascii_case("minute") {
            return Some(now.minute() as i32);
        } else if prop_name.eq_ignore_ascii_case("second") {
            return Some(now.second() as i32);
        } else if prop_name.eq_ignore_ascii_case("millisecond") {
            return Some((now.nanosecond() / 1_000_000) as i32);
        }
        return None;
    }

    if obj_name_raw.eq_ignore_ascii_case("window") {
        let rect = get_window_rect_for_target("").unwrap_or_default();

        if prop_name.eq_ignore_ascii_case("x") || prop_name.eq_ignore_ascii_case("left") {
            return Some(rect.left);
        } else if prop_name.eq_ignore_ascii_case("y") || prop_name.eq_ignore_ascii_case("top") {
            return Some(rect.top);
        } else if prop_name.eq_ignore_ascii_case("right") {
            return Some(rect.right);
        } else if prop_name.eq_ignore_ascii_case("bottom") {
            return Some(rect.bottom);
        } else if prop_name.eq_ignore_ascii_case("width") || prop_name.eq_ignore_ascii_case("w") {
            return Some((rect.right - rect.left).max(0));
        } else if prop_name.eq_ignore_ascii_case("height") || prop_name.eq_ignore_ascii_case("h") {
            return Some((rect.bottom - rect.top).max(0));
        } else if prop_name.eq_ignore_ascii_case("centerx") || prop_name.eq_ignore_ascii_case("cx") {
            return Some(rect.left + ((rect.right - rect.left) / 2));
        } else if prop_name.eq_ignore_ascii_case("centery") || prop_name.eq_ignore_ascii_case("cy") {
            return Some(rect.top + ((rect.bottom - rect.top) / 2));
        } else if let Some(crect) = get_client_rect_for_target("") {
            if prop_name.eq_ignore_ascii_case("client_x") || prop_name.eq_ignore_ascii_case("client_left") {
                return Some(crect.left);
            } else if prop_name.eq_ignore_ascii_case("client_y") || prop_name.eq_ignore_ascii_case("client_top") {
                return Some(crect.top);
            } else if prop_name.eq_ignore_ascii_case("client_w") || prop_name.eq_ignore_ascii_case("client_width") {
                return Some((crect.right - crect.left).max(0));
            } else if prop_name.eq_ignore_ascii_case("client_h") || prop_name.eq_ignore_ascii_case("client_height") {
                return Some((crect.bottom - crect.top).max(0));
            }
        }
        return None;
    }

    if prop_name.eq_ignore_ascii_case("tonumber") {
        let mut found_str = None;
        let mut is_text_var = false;
        {
            let text_vars = TEXT_VARIABLES.lock();
            if let Some(val) = text_vars.get(obj_name_raw) {
                found_str = Some(val.clone());
                is_text_var = true;
            }
        }

        if found_str.is_none() {
            let vars = RUNTIME_VARIABLES.lock();
            if let Some(val) = vars.get(obj_name_raw) {
                found_str = Some(val.to_string());
            }
        }

        if let Some(s) = found_str {
            let digit_str: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
            let parsed_val = digit_str.parse::<i32>().unwrap_or(0);
            if is_text_var {
                let mut text_vars = TEXT_VARIABLES.lock();
                text_vars.remove(obj_name_raw);
            }

            let mut vars = RUNTIME_VARIABLES.lock();
            vars.insert(obj_name_raw.to_string(), parsed_val as f64);
            return Some(parsed_val);
        }
    }

    None
}

fn get_object_property_text_value(token: &str) -> Option<String> {
    let (obj_raw, prop_raw) = token.split_once('.')?;
    let obj_name_raw = obj_raw.trim();
    let prop_name = prop_raw.trim();

    if obj_name_raw.eq_ignore_ascii_case("system") {
        let now = chrono::Local::now();
        if prop_name.eq_ignore_ascii_case("date") {
            return Some(now.format("%Y-%m-%d").to_string());
        } else if prop_name.eq_ignore_ascii_case("time") {
            return Some(now.format("%H:%M:%S").to_string());
        }
        return None;
    }

    if obj_name_raw.eq_ignore_ascii_case("window") && prop_name.eq_ignore_ascii_case("title") {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return Some(String::new());
        }

        return window_title(hwnd).or_else(|| Some(String::new()));
    }

    if obj_name_raw.eq_ignore_ascii_case("clipboard") && prop_name.eq_ignore_ascii_case("text") {
        let text = arboard::Clipboard::new()
            .ok()
            .and_then(|mut clipboard| clipboard.get_text().ok())
            .unwrap_or_default();
        return Some(text);
    }

    if prop_name.eq_ignore_ascii_case("tostring") {
        let mut found_str = None;
        let mut is_runtime_var = false;
        {
            let vars = RUNTIME_VARIABLES.lock();
            if let Some(val) = vars.get(obj_name_raw) {
                let num = *val;
                let s = if num.fract() == 0.0 {
                    (num as i64).to_string()
                } else {
                    num.to_string()
                };
                found_str = Some(s);
                is_runtime_var = true;
            }
        }

        if found_str.is_none() {
            let text_vars = TEXT_VARIABLES.lock();
            if let Some(val) = text_vars.get(obj_name_raw) {
                found_str = Some(val.clone());
            }
        }

        if let Some(s) = found_str {
            let filtered: String = s.chars().filter(|c| !c.is_ascii_digit()).collect();
            if is_runtime_var {
                let mut vars = RUNTIME_VARIABLES.lock();
                vars.remove(obj_name_raw);
            }
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.insert(obj_name_raw.to_string(), filtered.clone());
            return Some(filtered);
        }

        return Some(String::new());
    }

    None
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }

    a
}

fn lcm_i64(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        return 0;
    }

    let gcd = gcd_i64(a, b);
    let reduced = a / gcd;
    reduced.checked_mul(b).unwrap_or(i64::MAX).abs()
}

fn factorial_u128(n: u64) -> u128 {
    let mut result = 1u128;
    for value in 2..=n {
        result = result.saturating_mul(value as u128);
    }
    result
}

fn permutation_u128(n: u64, k: u64) -> u128 {
    if k > n {
        return 0;
    }

    let mut result = 1u128;
    for value in (n - k + 1)..=n {
        result = result.saturating_mul(value as u128);
    }
    result
}

fn combination_u128(n: u64, k: u64) -> u128 {
    if k > n {
        return 0;
    }

    let choose = k.min(n - k);
    if choose == 0 {
        return 1;
    }

    let mut result = 1u128;
    for i in 0..choose {
        let numerator = (n - i) as u128;
        let denominator = (i + 1) as u128;
        result = result.saturating_mul(numerator) / denominator;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{
        CUSTOM_TABLES_STORE, RUNTIME_VARIABLES, TEXT_VARIABLES, evaluate_math_expression,
        evaluate_math_expression_f64, resolve_expression_argument_text,
        resolve_text_variable_value, smart_set_variable_from_expression,
    };
    use crate::overlay::interpolate_variables;

    #[test]
    fn substr_and_len_support_text_variables() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        {
            let mut runtime_vars = RUNTIME_VARIABLES.lock();
            runtime_vars.clear();
        }
        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.clear();
            text_vars.insert("player_name".to_string(), "DungeonBoss".to_string());
        }

        assert_eq!(
            resolve_text_variable_value("substr(player_name, 0, 7)").as_deref(),
            Some("Dungeon")
        );
        assert_eq!(evaluate_math_expression("len(player_name)"), 11);
        assert_eq!(
            evaluate_math_expression("contains(substr(player_name, 7, 4), Boss)"),
            1
        );

        smart_set_variable_from_expression("name_head", "substr(player_name, 0, 4)");
        smart_set_variable_from_expression("name_len", "len(player_name)");

        {
            let text_vars = TEXT_VARIABLES.lock();
            assert_eq!(text_vars.get("name_head").map(String::as_str), Some("Dung"));
        }
        {
            let runtime_vars = RUNTIME_VARIABLES.lock();
            assert_eq!(runtime_vars.get("name_len").copied(), Some(11.0));
        }

        {
            let mut runtime_vars = RUNTIME_VARIABLES.lock();
            runtime_vars.clear();
        }
        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.clear();
        }
    }

    #[test]
    fn delay_ms_supports_variable_math_and_parentheses() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        RUNTIME_VARIABLES.lock().clear();
        TEXT_VARIABLES.lock().clear();

        smart_set_variable_from_expression("attack_launch", "0.3");

        let mut step = crate::model::MacroStep::default();
        step.wait_time_unit = "h".to_string();
        step.delay_expr = "(attack_launch + 1)".to_string();
        assert_eq!(step.get_delay_ms(), 4_680_000);

        step.delay_expr = "({attack_launch} + 1)".to_string();
        assert_eq!(step.get_delay_ms(), 4_680_000);

        step.delay_expr = "attack_launch + 1".to_string();
        assert_eq!(step.get_delay_ms(), 4_680_000);

        RUNTIME_VARIABLES.lock().clear();
        TEXT_VARIABLES.lock().clear();
    }

    #[test]
    fn char_at_whitespace_comparison_and_dynamic_variable_names_work() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        RUNTIME_VARIABLES.lock().clear();
        TEXT_VARIABLES.lock().clear();

        smart_set_variable_from_expression("text", "a b");
        smart_set_variable_from_expression("space", "\" \"");
        smart_set_variable_from_expression("index", "2");
        smart_set_variable_from_expression("item[{index}]", "hello");

        assert_eq!(
            resolve_text_variable_value("charat(text, 1)").as_deref(),
            Some(" ")
        );
        assert_eq!(evaluate_math_expression("charat(text, 1) == \" \""), 1);
        assert_eq!(evaluate_math_expression("space == \" \""), 1);
        assert_eq!(
            resolve_text_variable_value("item[2]").as_deref(),
            Some("hello")
        );
        assert_eq!(
            resolve_text_variable_value("item[{index}]").as_deref(),
            Some("hello")
        );

        RUNTIME_VARIABLES.lock().clear();
        TEXT_VARIABLES.lock().clear();
    }

    #[test]
    fn div_mod_and_power_work() {
        assert_eq!(evaluate_math_expression("5^2"), 25);
        assert_eq!(evaluate_math_expression("2^3^2"), 512);
        assert_eq!(evaluate_math_expression("div(5, 2)"), 2);
        assert_eq!(evaluate_math_expression("mod(5, 2)"), 1);
        assert_eq!(evaluate_math_expression("3 + 2^3 * 2"), 19);
    }

    #[test]
    fn e_and_log_functions_work() {
        assert!((evaluate_math_expression_f64("math.e") - std::f64::consts::E).abs() < 0.000001);
        assert!((evaluate_math_expression_f64("math.pi") - std::f64::consts::PI).abs() < 0.000001);
        assert!((evaluate_math_expression_f64("exp(1)") - std::f64::consts::E).abs() < 0.000001);
        assert!((evaluate_math_expression_f64("log(math.e)") - 1.0).abs() < 0.000001);
        assert!((evaluate_math_expression_f64("ln(math.e)") - 1.0).abs() < 0.000001);
        assert!((evaluate_math_expression_f64("log10(1000)") - 3.0).abs() < 0.000001);

        let _guard = super::super::tests::TEST_MUTEX
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        RUNTIME_VARIABLES.lock().insert("e".to_string(), 25.0);
        RUNTIME_VARIABLES.lock().insert("pi".to_string(), 42.0);
        assert_eq!(evaluate_math_expression("e"), 25);
        assert_eq!(evaluate_math_expression("pi"), 42);
        assert_eq!(evaluate_math_expression("e == 25"), 1);
        assert_eq!(evaluate_math_expression("e + 5"), 30);
        RUNTIME_VARIABLES.lock().remove("e");
        RUNTIME_VARIABLES.lock().remove("pi");
    }

    #[test]
    fn comparisons_return_numeric_truth_values() {
        assert_eq!(evaluate_math_expression("5 > 2"), 1);
        assert_eq!(evaluate_math_expression("5 < 2"), 0);
        assert_eq!(evaluate_math_expression("5 >= 5"), 1);
        assert_eq!(evaluate_math_expression("5 != 5"), 0);
        assert_eq!(evaluate_math_expression("2 + 3 == 5"), 1);
    }

    #[test]
    fn clamp_between_and_text_helpers_work() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        {
            let mut runtime_vars = RUNTIME_VARIABLES.lock();
            runtime_vars.clear();
        }
        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.clear();
            text_vars.insert("player_name".to_string(), "  DungeonBoss  ".to_string());
        }

        assert_eq!(evaluate_math_expression("clamp(120, 0, 100)"), 100);
        assert_eq!(evaluate_math_expression("between(7, 1, 10)"), 1);
        assert_eq!(
            resolve_text_variable_value("concat(trim(player_name), \"-\", upper(\"ok\"))")
                .as_deref(),
            Some("DungeonBoss-OK")
        );
        assert_eq!(
            resolve_text_variable_value("lower(trim(player_name))").as_deref(),
            Some("dungeonboss")
        );

        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.clear();
        }
    }

    #[test]
    fn hex_literals_and_hex_variables_in_math_work() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        assert_eq!(evaluate_math_expression_f64("0x10"), 16.0);
        assert_eq!(evaluate_math_expression_f64("0x10 + 4"), 20.0);
        assert_eq!(evaluate_math_expression_f64("0x20 - 0x10"), 16.0);

        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.insert("pos".to_string(), "0x1000".to_string());
        }
        assert_eq!(evaluate_math_expression_f64("pos + 4"), 4100.0);
        assert_eq!(interpolate_variables("{pos}"), "0x1000");
        assert_eq!(interpolate_variables("{pos + 4}"), "4100");
        assert_eq!(
            interpolate_variables("while ($true) { Start-Sleep -Seconds 1 }"),
            "while ($true) { Start-Sleep -Seconds 1 }"
        );

        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.clear();
        }
    }

    #[test]
    fn hypot_and_distance_math_functions_work() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        // 2D hypot
        assert!((evaluate_math_expression_f64("hypot(3, 4)") - 5.0).abs() < 1e-9);
        // 3D hypot
        assert!((evaluate_math_expression_f64("hypot(1, 2, 2)") - 3.0).abs() < 1e-9);
        // 2D distance
        assert!((evaluate_math_expression_f64("distance(0, 0, 3, 4)") - 5.0).abs() < 1e-9);
        assert!((evaluate_math_expression_f64("dist(10, 20, 13, 24)") - 5.0).abs() < 1e-9);
        // 3D distance
        assert!((evaluate_math_expression_f64("distance(1, 2, 3, 1, 2, 6)") - 3.0).abs() < 1e-9);
        assert!((evaluate_math_expression_f64("dist(0, 0, 0, 1, 2, 2)") - 3.0).abs() < 1e-9);
    }

    #[test]
    fn table_nearest_and_cell_functions_work() {
        let _guard = super::super::tests::TEST_MUTEX.lock().unwrap();
        use crate::model::{CustomTable, CustomTableRow};

        let test_table = CustomTable {
            id: 999,
            name: "TestMap".to_string(),
            enabled: true,
            columns: vec!["x".to_string(), "y".to_string(), "z".to_string()],
            rows: vec![
                CustomTableRow {
                    id: 1,
                    enabled: true,
                    name: "obj_a".to_string(),
                    values: vec!["100.0".to_string(), "200.0".to_string(), "0.0".to_string()],
                    ..Default::default()
                },
                CustomTableRow {
                    id: 2,
                    enabled: true,
                    name: "obj_b".to_string(),
                    values: vec!["10.0".to_string(), "20.0".to_string(), "5.0".to_string()],
                    ..Default::default()
                },
                CustomTableRow {
                    id: 3,
                    enabled: false, // disabled should be skipped
                    name: "obj_disabled".to_string(),
                    values: vec!["11.0".to_string(), "20.0".to_string(), "5.0".to_string()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        {
            let mut store = CUSTOM_TABLES_STORE.lock();
            store.clear();
            store.push(test_table);
        }

        // Test nearest dist to (11, 20, 5) -> closest is obj_b (dist = 1.0)
        let dist = evaluate_math_expression_f64("table_nearest_dist(\"TestMap\", 11, 20, 5)");
        assert!((dist - 1.0).abs() < 1e-6);

        // Check auto-populated variables
        assert_eq!(
            TEXT_VARIABLES.lock().get("nearest_name").cloned(),
            Some("obj_b".to_string())
        );
        assert!((RUNTIME_VARIABLES.lock().get("nearest_dist").copied().unwrap_or(0.0) - 1.0).abs() < 1e-6);
        assert!((RUNTIME_VARIABLES.lock().get("nearest_x").copied().unwrap_or(0.0) - 10.0).abs() < 1e-6);
        assert!((RUNTIME_VARIABLES.lock().get("nearest_y").copied().unwrap_or(0.0) - 20.0).abs() < 1e-6);
        assert!((RUNTIME_VARIABLES.lock().get("nearest_z").copied().unwrap_or(0.0) - 5.0).abs() < 1e-6);

        // Test table_cell
        assert_eq!(
            resolve_expression_argument_text("table_cell(\"TestMap\", \"obj_a\", \"x\")"),
            "100.0"
        );
        assert_eq!(
            resolve_expression_argument_text("table_cell(\"TestMap\", \"obj_b\", \"z\")"),
            "5.0"
        );

        // Clean up
        CUSTOM_TABLES_STORE.lock().clear();
        RUNTIME_VARIABLES.lock().clear();
        TEXT_VARIABLES.lock().clear();
    }

    #[test]
    fn test_window_expression_syntax() {
        // Non-existent window should return 0.0 safely without panic
        assert_eq!(evaluate_math_expression_f64("window.x(NonExistentWindow_XYZ)"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.x(\"NonExistentWindow_XYZ\")"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.x(NonExistentWindow_XYZ) + 15"), 15.0);
        assert_eq!(evaluate_math_expression_f64("window.width(NonExistentWindow_XYZ) * 2"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.centerX(NonExistentWindow_XYZ)"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.centerY(NonExistentWindow_XYZ)"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.right(NonExistentWindow_XYZ)"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.bottom(NonExistentWindow_XYZ)"), 0.0);
        assert_eq!(resolve_text_variable_value("window.title(NonExistentWindow_XYZ)"), Some(String::new()));

        // Window height tests
        assert_eq!(evaluate_math_expression_f64("window.height(NonExistentWindow_XYZ)"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.height(\"NonExistentWindow_XYZ\")"), 0.0);
        assert_eq!(evaluate_math_expression_f64("window.h(NonExistentWindow_XYZ)"), 0.0);

        // Complex expressions with window lookups
        assert_eq!(
            super::evaluate_interpolated_math_expression("{Window.x(Android 2) + (Window.width(Android 2) / 2)}"),
            0
        );
        assert_eq!(
            super::evaluate_interpolated_math_expression("{Window.y(Android 2) + (Window.height(Android 2) / 2)}"),
            0
        );
        assert_eq!(
            super::evaluate_interpolated_math_expression("{Window.y(Android 2) + ("),
            0
        );

        // Interpolation with variable containing window name
        {
            let mut text_vars = TEXT_VARIABLES.lock();
            text_vars.insert("my_win".to_string(), "NonExistentWindow_XYZ".to_string());
        }
        assert_eq!(evaluate_math_expression_f64("window.x({my_win}) + 20"), 20.0);
        assert_eq!(evaluate_math_expression_f64("window.x(my_win) + 20"), 20.0);
        TEXT_VARIABLES.lock().remove("my_win");
    }
}
