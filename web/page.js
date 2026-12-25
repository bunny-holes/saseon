// What the parts of page.css do beyond links and forms. A page works without any of it: each function finds what asks for it by an
// attribute, or takes a field, and makes that easier. The words a person reads come from the page, in its own language.

/**
 * Buttons with `data-copy` copy what it holds, and say so for a moment.
 * @param {{ done: string, failed: string }} words
 */
export function copies({ done, failed }) {
  // What each button says otherwise, while it says that.
  const says = new WeakMap();
  document.addEventListener("click", async (event) => {
    const button = event.target.closest("[data-copy]");
    if (!button) return;
    const told = says.get(button) ?? { before: button.textContent };
    says.set(button, told);
    try {
      await navigator.clipboard.writeText(button.dataset.copy);
      button.textContent = done;
    } catch {
      button.textContent = failed;
    }
    clearTimeout(told.timer);
    told.timer = setTimeout(() => {
      button.textContent = told.before;
      says.delete(button);
    }, 1500);
  });
}

/**
 * A form that is on its way is not sent once more: people press twice, and hold keys. One that is answered with a file leaves the page as it
 * is, so after a while it can be sent again.
 */
export function sendsOnce() {
  let sent = new WeakSet();
  document.addEventListener("submit", (event) => {
    const form = event.target;
    if (event.defaultPrevented || form.getAttribute("method")?.toLowerCase() !== "post") return;
    if (sent.has(form)) return event.preventDefault();
    sent.add(form);
    setTimeout(() => sent.delete(form), 8000);
  });
  // A page that the browser kept is as it was when it was left.
  addEventListener("pageshow", (event) => {
    if (event.persisted) sent = new WeakSet();
  });
}

/** Each `<time datetime>` tells the whole time, in the reader's own zone, when it is pointed at. */
export function tellsTimes(locale = document.documentElement.lang) {
  for (const time of document.querySelectorAll("time[datetime]")) {
    const at = new Date(time.dateTime);
    if (Number.isNaN(at.getTime())) continue;
    time.title = at.toLocaleString(locale, { dateStyle: "long", timeStyle: "short" });
  }
}

/**
 * Buttons with `data-hides` take away the `.notice` they are in. The server is told not to show it again by a cookie that is called so, until the
 * time in `data-until`, or for a year.
 */
export function hides() {
  document.addEventListener("click", (event) => {
    const button = event.target.closest("[data-hides]");
    if (!button) return;
    const { hides, until } = button.dataset;
    const ends = until ? new Date(until) : new Date(Date.now() + 365 * 24 * 60 * 60 * 1000);
    document.cookie = `${encodeURIComponent(hides)}=true; path=/; expires=${ends.toUTCString()}; samesite=lax`;
    button.closest(".notice")?.remove();
  });
}

/** A label with `data-shows` has a box that shows what is written in the password field of that id. */
export function showsPasswords() {
  for (const label of document.querySelectorAll("[data-shows]")) {
    const field = document.getElementById(label.dataset.shows);
    label.hidden = false;
    label.querySelector("input").addEventListener("change", (event) => {
      field.type = event.target.checked ? "text" : "password";
    });
  }
}

/** Command or Control with Enter sends the form of a text area, but not while a syllable is still being put together. */
export function sendsByKey() {
  document.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || event.repeat || !(event.metaKey || event.ctrlKey) || event.isComposing) return;
    const field = event.target.closest("textarea");
    if (!field?.form) return;
    event.preventDefault();
    field.form.requestSubmit(field.form.querySelector("button.main"));
  });
}

/**
 * What changes soon is read again: each element with an id and `data-live="<seconds>"` is replaced by itself as the page has it then. It ends
 * when the server leaves the attribute out. Nothing is replaced while somebody is in it, or while the page is not looked at.
 */
export function refreshes() {
  const parts = [...document.querySelectorAll("[data-live][id]")];
  if (!parts.length) return;
  const seconds = Math.max(2, Math.min(...parts.map((part) => Number(part.dataset.live) || 5)));
  setTimeout(async () => {
    const busy = document.querySelector("[data-live] :is(details[open], :focus)");
    if (!document.hidden && !busy) {
      try {
        const answer = await fetch(location.href);
        if (answer.redirected) return;
        const page = new DOMParser().parseFromString(await answer.text(), "text/html");
        for (const part of answer.ok ? parts : []) {
          const now = page.getElementById(part.id);
          if (now && now.outerHTML !== part.outerHTML) part.replaceWith(document.adoptNode(now));
          else if (!now) part.removeAttribute("data-live");
        }
      } catch {
        // A server that is away for a moment is asked again.
      }
    }
    refreshes();
  }, seconds * 1000);
}

/**
 * Files that are pasted or dropped into `field` are sent to the address `to`, each as `file`, and the text the answer has for it is put
 * where it was dropped.
 * @param {HTMLTextAreaElement} field
 * @param {{ to: string, read: (answer: any) => string | undefined, busy: (name: string) => string, failed: (name: string, answer?: any) => string }} how
 */
export function takesFiles(field, { to, read, busy, failed }) {
  const put = (before, after) => {
    const at = field.value.indexOf(before);
    if (at >= 0) field.setRangeText(after, at, at + before.length, "end");
  };
  const send = async (files) => {
    for (const file of files) {
      const mark = busy(file.name);
      field.setRangeText(mark, field.selectionStart, field.selectionEnd, "end");
      const form = new FormData();
      form.append("file", file);
      try {
        const answer = await (await fetch(to, { method: "POST", body: form })).json();
        put(mark, read(answer) ?? failed(file.name, answer));
      } catch {
        put(mark, failed(file.name));
      }
    }
  };
  const takes = (event, from) => {
    if (!from?.files.length) return;
    event.preventDefault();
    send([...from.files]);
  };
  // What is copied from a table is a text and a picture of it: the text is meant.
  field.addEventListener("paste", (event) => {
    if (!event.clipboardData.types.includes("text/plain")) takes(event, event.clipboardData);
  });
  field.addEventListener("drop", (event) => takes(event, event.dataTransfer));
  field.addEventListener("dragover", (event) => {
    if (event.dataTransfer?.types.includes("Files")) event.preventDefault();
  });
}

/**
 * A button under `field` shows what the server makes of its text, and goes back to writing.
 * @param {HTMLTextAreaElement} field
 * @param {{ ask: (text: string) => Promise<string>, words: { show: string, back: string } }} how `ask` gives HTML that the server has made safe
 */
export function previews(field, { ask, words }) {
  const button = document.createElement("button");
  const shown = document.createElement("div");
  button.type = "button";
  button.className = "link";
  button.textContent = words.show;
  shown.className = "card prose";
  shown.hidden = true;
  field.after(button, shown);
  button.addEventListener("click", async () => {
    if (shown.hidden) shown.innerHTML = await ask(field.value);
    shown.hidden = !shown.hidden;
    field.hidden = !shown.hidden;
    button.textContent = shown.hidden ? words.show : words.back;
  });
}

/**
 * A button under `field` opens a list of texts that somebody keeps, and the one they choose goes in where they were writing. They are asked for
 * when it opens first.
 * @param {HTMLTextAreaElement} field
 * @param {{ ask: () => Promise<{ name: string, text: string }[]>, words: { open: string, none: string, failed: string } }} how
 */
export function inserts(field, { ask, words }) {
  const button = document.createElement("button");
  const list = document.createElement("div");
  button.type = "button";
  button.className = "link";
  button.textContent = words.open;
  list.className = "menu";
  list.popover = "auto";
  list.ariaLabel = words.open;
  list.setAttribute("role", "group");
  button.popoverTargetElement = list;
  field.after(button, list);
  const says = (text) => {
    const told = document.createElement("p");
    told.textContent = text;
    list.replaceChildren(told);
  };
  const choice = ({ name, text }) => {
    const one = document.createElement("button");
    one.type = "button";
    one.textContent = name;
    one.title = text;
    one.addEventListener("click", () => {
      field.setRangeText(text, field.selectionStart, field.selectionEnd, "end");
      field.dispatchEvent(new Event("input", { bubbles: true }));
      list.hidePopover();
      field.focus();
    });
    return one;
  };
  let asked = false;
  list.addEventListener("beforetoggle", async (event) => {
    if (event.newState !== "open" || asked) return;
    asked = true;
    says("…");
    try {
      const texts = await ask();
      if (texts.length) list.replaceChildren(...texts.map(choice));
      else says(words.none);
    } catch {
      asked = false;
      says(words.failed);
    }
  });
}

/**
 * While a word that begins with one of the marks of `kinds` is written in `field`, what fits it is offered under the field.
 * @param {HTMLTextAreaElement} field
 * @param {Record<string, (written: string) => Promise<{ text: string, about?: string }[]>>} kinds what a mark stands for, as `{ "@": find }`
 */
export function suggests(field, kinds) {
  const marks = Object.keys(kinds).join("").replace(/[\]\\^-]/g, "\\$&");
  const word = new RegExp(`(?:^|\\s)([${marks}])([\\p{L}\\p{N}_.\\-:]*)$`, "u");
  const list = document.createElement("ul");
  list.className = "suggest";
  list.id = `suggest-${(suggests.count = (suggests.count ?? 0) + 1)}`;
  list.role = "listbox";
  list.hidden = true;
  field.after(list);
  field.setAttribute("aria-controls", list.id);
  field.setAttribute("aria-autocomplete", "list");
  let turn = 0;
  let from = 0;
  const close = () => {
    turn += 1;
    list.hidden = true;
    field.removeAttribute("aria-activedescendant");
  };
  const mark = (item) => {
    for (const one of list.children) one.ariaSelected = String(one === item);
    if (item) field.setAttribute("aria-activedescendant", item.id);
  };
  const choose = (item) => {
    if (!item) return;
    field.setRangeText(`${item.dataset.text} `, from, field.selectionStart, "end");
    close();
    field.focus();
  };
  field.addEventListener("input", async () => {
    const before = field.value.slice(0, field.selectionStart);
    const found = before.match(word);
    close();
    if (!found) return;
    const now = turn;
    const fits = await kinds[found[1]](found[2]).catch(() => []);
    if (now !== turn || !fits.length) return;
    from = before.length - found[2].length - 1;
    list.replaceChildren(
      ...fits.map(({ text, about }, at) => {
        const item = document.createElement("li");
        item.role = "option";
        item.id = `${list.id}-${at}`;
        item.dataset.text = text;
        item.textContent = about ? `${text} ${about}` : text;
        item.addEventListener("pointerdown", (event) => {
          event.preventDefault();
          choose(item);
        });
        return item;
      }),
    );
    list.hidden = false;
    mark(list.firstElementChild);
  });
  field.addEventListener("keydown", (event) => {
    if (list.hidden || event.isComposing) return;
    const now = list.querySelector('[aria-selected="true"]');
    if (event.key === "ArrowDown") mark(now?.nextElementSibling ?? list.firstElementChild);
    else if (event.key === "ArrowUp") mark(now?.previousElementSibling ?? list.lastElementChild);
    else if ((event.key === "Enter" && !event.metaKey && !event.ctrlKey) || event.key === "Tab") choose(now);
    else if (event.key === "Escape") close();
    else return;
    event.preventDefault();
    event.stopImmediatePropagation();
  });
  field.addEventListener("blur", close);
}

/** A box with `data-all="<selector>"` picks all of those boxes at once. */
export function picksAll() {
  for (const all of document.querySelectorAll("input[data-all]")) {
    const boxes = () => [...document.querySelectorAll(all.dataset.all)];
    all.hidden = false;
    all.addEventListener("change", () => boxes().forEach((box) => (box.checked = all.checked)));
    document.addEventListener("change", (event) => {
      if (!event.target.matches(all.dataset.all)) return;
      const picked = boxes().filter((box) => box.checked).length;
      all.checked = picked > 0 && picked === boxes().length;
      all.indeterminate = picked > 0 && !all.checked;
    });
  }
}

/** A field with `data-sift="<selector>"` leaves of those elements the ones that have all the words written in it. */
export function sifts() {
  for (const field of document.querySelectorAll("input[data-sift]")) {
    field.addEventListener("input", () => {
      const words = field.value.toLowerCase().split(/\s+/).filter(Boolean);
      for (const one of document.querySelectorAll(field.dataset.sift)) {
        const text = one.textContent.toLowerCase();
        one.hidden = !words.every((word) => text.includes(word));
      }
    });
  }
}

/**
 * Elements with `data-card` are dragged onto those with `data-column`. What a drop does is what the button `data-to="<column>"` in the card does,
 * so a card without it goes nowhere, and whoever does not drag presses it. Where the form of that button has fields `data-above` and `data-below`,
 * they get the `data-card` of the cards between which it was dropped, and nothing where there is none.
 */
export function dragsCards() {
  // The same thing may have a card in more than one column: what is dragged is this one.
  let dragged = null;
  for (const card of document.querySelectorAll("[data-card]")) {
    card.draggable = Boolean(card.querySelector("[data-to]"));
    card.addEventListener("dragstart", (event) => {
      dragged = card;
      event.dataTransfer.setData("text/plain", card.dataset.card);
      event.dataTransfer.effectAllowed = "move";
    });
    card.addEventListener("dragend", () => {
      dragged = null;
    });
  }
  for (const column of document.querySelectorAll("[data-column]")) {
    column.addEventListener("dragover", (event) => {
      if (!dragged) return;
      event.preventDefault();
      column.classList.add("over");
    });
    column.addEventListener("dragleave", () => column.classList.remove("over"));
    column.addEventListener("drop", (event) => {
      column.classList.remove("over");
      const button = dragged?.querySelector(`[data-to="${CSS.escape(column.dataset.column)}"]`);
      if (!button) return;
      event.preventDefault();
      const others = [...column.querySelectorAll("[data-card]")].filter((card) => card !== dragged);
      const middle = (card) => card.getBoundingClientRect().top + card.offsetHeight / 2;
      const next = others.findIndex((card) => event.clientY < middle(card));
      const at = next < 0 ? others.length : next;
      const put = (name, card) => {
        const field = button.form?.querySelector(`[data-${name}]`);
        if (field) field.value = card?.dataset.card ?? "";
      };
      put("above", others[at - 1]);
      put("below", others[at]);
      button.click();
    });
  }
}
