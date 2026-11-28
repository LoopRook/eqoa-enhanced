// Code in this file published in EQOA Enhanced 0.4.5 or earlier is MIT (see NOTICE). LoopRook's additions first published in 0.4.6 or later are under the GNU Affero General Public License v3 or later (see LICENSE); upstream and third-party code stays under its own license.
//! The outgoing chat queue `eqoa.actions` sends through: the line's capability, the queue and its cancellation. (The
//! `frontiers_forge.chat` adapter and the chat snapshot left with the FrontiersForge layer, 2026-11-28.)

use std::cell::RefCell;

thread_local! {
    static OUTGOING_CHAT: RefCell<Vec<(Option<u64>, String, Option<super::native::DiagnosticSink>)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn line_capability(line: &str) -> &'static str {
    if line.starts_with('/') {
        "eqoa.actions.command"
    } else {
        "eqoa.actions.chat"
    }
}

pub(crate) fn queue_outgoing_chat(msg: String) {
    queue_owned(None, msg, None);
}
fn queue_owned(
    owner: Option<u64>,
    msg: String,
    diagnostics: Option<super::native::DiagnosticSink>,
) -> bool {
    if report_route(&msg) {
        return false;
    }
    OUTGOING_CHAT.with(|q| {
        let mut q = q.borrow_mut();
        if q.len() >= 32 {
            return false;
        }
        q.push((owner, msg, diagnostics));
        true
    })
}
pub(crate) fn cancel_vm(vm: u64) {
    OUTGOING_CHAT.with(|q| q.borrow_mut().retain(|(owner, _, _)| *owner != Some(vm)));
}
pub(crate) fn report_route(text: &str) -> bool {
    super::gesture::is_forbidden_report_text(text)
}

pub(crate) fn take_outgoing_chat() -> Vec<String> {
    OUTGOING_CHAT.with(|q| {
        std::mem::take(&mut *q.borrow_mut())
            .into_iter()
            .map(|(_, line, _)| line)
            .collect()
    })
}

pub(crate) fn cancel_outgoing_chat(reason: &str) {
    OUTGOING_CHAT.with(|q| {
        for (_, _, sink) in q.borrow_mut().drain(..) {
            if let Some(sink) = sink {
                sink.record("frontiers_forge.chat.SendChatText", "cancelled", reason);
            }
        }
    });
}

    if let Some(snapshot) = super::native_core::CORE.with(|core| {
        let c = core.borrow();
        c.view.in_world.then(|| {
            let mut out = ChatSnapshot::default();
            let records = c
                .chat
                .iter()
                .rev()
                .take(MAX_CHAT_MESSAGES)
                .collect::<Vec<_>>();
            out.count = records.len() as u8;
            for (i, m) in records.into_iter().rev().enumerate() {
                let text = m["text"].as_str().unwrap_or("");
                let mut end = text.len().min(128);
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                out.messages[i].text[..end].copy_from_slice(&text.as_bytes()[..end]);
                out.messages[i].text_len = end as u8;
                out.messages[i].msg_type =
                    (m["color"]["r"].as_f64().unwrap_or(0.0) as f32).to_bits();
                out.messages[i].timestamp_ms = (m["time"].as_f64().unwrap_or(0.0) * 1000.0) as u32;
                out.messages[i].seq = m["seq"].as_u64().unwrap_or(0) as u32;
            }
            out
        })
    }) {
        return snapshot;
    }

    CHAT_HISTORY.with(|hist_cell| {
        let mut hist = hist_cell.borrow_mut();
        let raw_len = raw_chat.len();

        let mut k = raw_len;
        for candidate in 0..=raw_len {
            let prefix_len = raw_len - candidate;
            if prefix_len <= hist.len() {
                let hist_offset = hist.len() - prefix_len;
                let matches = (0..prefix_len).all(|i| {
                    let (raw_line, raw_col) = &raw_chat[i];
                    let (hist_line, hist_type, _) = &hist[hist_offset + i];
                    raw_line == hist_line && raw_col[0].to_bits() == *hist_type
                });
                if matches {
                    k = candidate;
                    break;
                }
            }
        }

        for i in (raw_len - k)..raw_len {
            let (raw_line, raw_col) = &raw_chat[i];
            let seq = CHAT_MONOTONIC_SEQ.with(|s| {
                let val = s.get();
                s.set(val.wrapping_add(1));
                val
            });
            if hist.len() >= 64 {
                hist.pop_front();
            }
            hist.push_back((raw_line.clone(), raw_col[0].to_bits(), seq));
        }

        let count = hist.len().min(MAX_CHAT_MESSAGES);
        let mut messages = [ChatMessageSnapshot::default(); MAX_CHAT_MESSAGES];
        let offset = hist.len() - count;
        for i in 0..count {
            let (line, msg_type, seq) = &hist[offset + i];
            let mut text_buf = [0u8; 128];
            let b = line.as_bytes();
            let mut len = b.len().min(128);
            while len > 0 && !line.is_char_boundary(len) {
                len -= 1;
            }
            text_buf[..len].copy_from_slice(&b[..len]);
            messages[i] = ChatMessageSnapshot {
                text: text_buf,
                text_len: len as u8,
                msg_type: *msg_type,
                timestamp_ms: now_ms,
                seq: *seq,
            };
        }

        ChatSnapshot {
            count: count as u8,
            messages,
        }
    })
}
