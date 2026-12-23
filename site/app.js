(() => {
  const linkError = (el, shown) => {
    const errorId = el.dataset.error;
    if (!errorId) return;
    const ids = (el.getAttribute("aria-describedby") || "")
      .split(/\s+/)
      .filter((id) => id && id !== errorId);
    if (shown) ids.push(errorId);
    if (ids.length) el.setAttribute("aria-describedby", ids.join(" "));
    else el.removeAttribute("aria-describedby");
  };

  const form = document.getElementById("deletion-form");
  if (!form) return;

  const announcer = document.createElement("div");
  announcer.setAttribute("aria-live", "polite");
  announcer.classList.add("visually-hidden");
  document.body.append(announcer);

  let announceTimer;
  let announcedField;
  const flagged = new WeakSet();
  const announced = new WeakSet();
  const hasUserInvalid = CSS.supports("selector(:user-invalid)");
  const dirtyFallback = new WeakMap();

  const spokenText = (node) => {
    const copy = node.cloneNode(true);
    copy.querySelectorAll('[aria-hidden="true"]').forEach((n) => n.remove());
    copy.querySelectorAll('[role="img"][aria-label]').forEach((n) => {
      n.replaceWith(`${n.getAttribute("aria-label")}: `);
    });
    return copy.textContent.replace(/\s+/g, " ").trim();
  };

  const announceError = (el) => {
    const error = document.getElementById(el.dataset.error);
    if (!error) return;
    const label = el.labels?.[0] ? `${spokenText(el.labels[0])}: ` : "";
    clearTimeout(announceTimer);
    announcer.textContent = "";
    announcedField = el;
    announceTimer = setTimeout(() => {
      announcer.textContent = label + spokenText(error);
    }, 500);
  };

  const syncAria = (el, announce = false) => {
    if (!el.matches?.("input, select, textarea")) return;
    const invalid = hasUserInvalid
      ? el.matches(":user-invalid")
      : el.classList.contains("user-invalid-fallback");
    if (invalid) {
      if (announce && !announced.has(el)) {
        announceError(el);
        announced.add(el);
      }
      el.setAttribute("aria-invalid", "true");
      linkError(el, true);
      flagged.add(el);
    } else if (flagged.has(el) || el.getAttribute("aria-invalid") !== "true") {
      el.setAttribute("aria-invalid", "false");
      linkError(el, false);
      flagged.delete(el);
      announced.delete(el);
      if (announcedField === el) {
        clearTimeout(announceTimer);
        announcer.textContent = "";
      }
    }
  };

  const updateFallback = (el) => {
    const isValid = el.validity.valid;
    el.classList.toggle("user-invalid-fallback", !isValid);
    el.classList.toggle("user-valid-fallback", isValid);
  };

  form.querySelectorAll("input, select, textarea").forEach((el) => {
    el.setAttribute("aria-invalid", "false");
  });

  form.addEventListener(
    "blur",
    (e) => {
      const el = e.target;
      if (!hasUserInvalid && el.checkValidity) {
        const st = dirtyFallback.get(el) || { interacted: false, blurred: false };
        st.blurred = true;
        dirtyFallback.set(el, st);
        if (st.interacted) updateFallback(el);
      }
      syncAria(el, true);
    },
    true
  );

  form.addEventListener("input", (e) => {
    const el = e.target;
    if (!hasUserInvalid && el.checkValidity) {
      const st = dirtyFallback.get(el) || { interacted: false, blurred: false };
      st.interacted = true;
      dirtyFallback.set(el, st);
      if (st.blurred) updateFallback(el);
    }
    if (el.hasAttribute("aria-invalid")) syncAria(el);
  });

  form.addEventListener(
    "change",
    (e) => {
      const el = e.target;
      if (!hasUserInvalid && el.checkValidity) {
        const st = dirtyFallback.get(el) || { interacted: false, blurred: false };
        st.interacted = true;
        dirtyFallback.set(el, st);
        updateFallback(el);
      }
      syncAria(el, true);
    },
    true
  );

  form.addEventListener(
    "invalid",
    (e) => {
      const el = e.target;
      if (!hasUserInvalid && el.checkValidity) {
        dirtyFallback.set(el, { interacted: true, blurred: true });
        updateFallback(el);
      }
      announced.add(el);
      syncAria(el);
    },
    true
  );

  const resultBox = document.getElementById("deletion-result");
  const summaryPre = document.getElementById("request-summary");
  const mailtoBtn = document.getElementById("mailto-btn");
  const copyBtn = document.getElementById("copy-btn");
  const copyStatus = document.getElementById("copy-status");
  const supportEmail = form.dataset.supportEmail || "eaquelxonline@gmail.com";

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    if (!form.checkValidity()) {
      const firstInvalid = form.querySelector(":invalid");
      if (firstInvalid) firstInvalid.focus();
      return;
    }

    const data = new FormData(form);
    const email = String(data.get("email") || "").trim();
    const playerName = String(data.get("player_name") || "").trim();
    const scope = String(data.get("scope") || "all");
    const notes = String(data.get("notes") || "").trim();
    const reqDate = new Date().toISOString().slice(0, 10);

    const scopeLabel =
      scope === "chat"
        ? "Yalnızca sohbet / oda kayıtları (Chat/room records only)"
        : "Tüm hesap ve ilişkili veriler (Full account and associated data)";

    const bodyText = [
      "BACKROOMS: LIMINAL — Veri / Hesap Silme Talebi (Deletion Request)",
      `Tarih / Date: ${reqDate}`,
      `E-posta / Email: ${email}`,
      `Oyuncu Adı veya ID / Player Name or ID: ${playerName || "(Belirtilmedi / Not provided)"}`,
      `Kapsam / Scope: ${scopeLabel}`,
      `Ek Not / Notes: ${notes || "-"}`,
      "",
      "Eaquel Studios ekibi bu talebi en geç 30 gün içinde sonuçlandıracaktır.",
      "Eaquel Studios will process this request within 30 days.",
    ].join("\n");

    summaryPre.textContent = bodyText;
    const subject = encodeURIComponent(
      `[BACKROOMS: LIMINAL] Veri / Hesap Silme Talebi — ${playerName || email}`
    );
    mailtoBtn.href = `mailto:${supportEmail}?subject=${subject}&body=${encodeURIComponent(bodyText)}`;
    resultBox.hidden = false;
    copyStatus.textContent = "";
    resultBox.scrollIntoView({ behavior: "smooth", block: "nearest" });
    summaryPre.focus();
  });

  if (copyBtn) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(summaryPre.textContent || "");
        copyStatus.textContent = "Talep metni panoya kopyalandı. / Request text copied to clipboard.";
      } catch {
        copyStatus.textContent =
          "Otomatik kopyalama yapılamadı; yukarıdaki metni seçip kopyalayabilirsiniz.";
      }
    });
  }
})();
