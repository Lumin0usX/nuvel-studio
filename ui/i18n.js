// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

// Translation catalogs and source aliases are loaded and validated by Rust.
(() => {
  'use strict';
  let language = 'th', ready = false, sequence = 0;
  let languages = Object.freeze(['en', 'th', 'ja', 'zh-CN']);
  let messages = Object.create(null), aliases = Object.create(null);
  const cache = new Map();
  const owns = (object, key) => Object.prototype.hasOwnProperty.call(object, key);
  function t(message, values = {}) {
    if (typeof message !== 'string') return message;
    const key = owns(messages, message) ? message : aliases[message] || message;
    const result = owns(messages, key) ? messages[key] : message;
    return result.replace(/\{(\w+)\}/g, (match, name) => owns(values, name) ? String(values[name]) : match);
  }
  function dictionary(value) {
    if (!value || typeof value !== 'object' || Array.isArray(value) || Object.values(value).some(text => typeof text !== 'string')) throw new Error(t('Could not load the selected language.'));
    return Object.freeze(Object.assign(Object.create(null), value));
  }
  async function load(value, request) {
    if (!languages.includes(value)) return false;
    const current = ++sequence;
    try {
      let catalog = cache.get(value);
      if (!catalog) {
        const response = await request('translations', value);
        if (response?.error || response?.language !== value || !Array.isArray(response.languages) || !response.languages.includes(value) || response.languages.some(item => typeof item !== 'string')) throw new Error(t('Could not load the selected language.'));
        const nextMessages = dictionary(response.messages), nextAliases = dictionary(response.aliases);
        if (!Object.keys(nextMessages).length || Object.values(nextAliases).some(key => !owns(nextMessages, key))) throw new Error(t('Could not load the selected language.'));
        catalog = {messages: nextMessages, aliases: nextAliases, languages: Object.freeze([...response.languages])};
        cache.set(value, catalog);
      }
      if (current !== sequence) return false;
      language = value; messages = catalog.messages; aliases = catalog.aliases; languages = catalog.languages; ready = true;
      if (typeof document !== 'undefined') document.documentElement.lang = value;
      return true;
    } catch (error) {
      if (current !== sequence) return false;
      throw error;
    }
  }
  function translatedValues(values) {
    return new Proxy(values, {get: (target, key) => t(target[key])});
  }
  // Capture only authored static copy, once. Never walk new media titles or filenames.
  let staticText = [], staticAttributes = [];
  function capture(root) {
    staticText = []; staticAttributes = [];
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    let item;
    while ((item = walker.nextNode())) {
      if (item.parentElement?.closest('script,style,svg,[data-no-i18n]')) continue;
      const key = item.textContent.trim();
      if (key) {
        const start = item.textContent.indexOf(key);
        staticText.push({node: item, key, before: item.textContent.slice(0, start), after: item.textContent.slice(start + key.length)});
      }
    }
    for (const element of root.querySelectorAll('[title],[placeholder],[aria-label]')) {
      if (element.closest('script,style,svg,[data-no-i18n]')) continue;
      for (const attribute of ['title', 'placeholder', 'aria-label']) {
        const key = element.getAttribute(attribute);
        if (key) staticAttributes.push({element, attribute, key});
      }
    }
  }
  function translateStatic() {
    const known = key => owns(messages, key) || owns(aliases, key);
    for (const {node, key, before, after} of staticText) if (node.isConnected && known(key)) node.textContent = before + t(key) + after;
    for (const {element, attribute, key} of staticAttributes) if (element.isConnected && known(key)) element.setAttribute(attribute, t(key));
  }
  function backend(text) {
    if (typeof text !== 'string') return text;
    if (owns(messages, text) || owns(aliases, text)) return t(text);
    if (language === 'th') return text;
    let match;
    if ((match = /^ไม่เกิน (\d+)p$/.exec(text))) return t('Up to {value}p', {value: match[1]});
    if ((match = /^ด้านยาวไม่เกิน (\d+)px$/.exec(text))) return t('Long edge up to {value}px', {value: match[1]});
    if ((match = /^บันทึกแล้ว (\d+) ภาพ( · กำลังตรวจสอบภาพถัดไป)?$/.exec(text))) return t(match[2] ? 'Saved {count} images · Checking the next image' : 'Saved {count} images', {count: match[1]});
    if ((match = /^ภาพจาก (.+) \((\d+) ภาพ\)$/.exec(text))) return t('Images from {host} ({count} images)', {host: match[1], count: match[2]});
    if ((match = /^ภาพจาก (\S+)$/.exec(text))) return t('Images from {host}', {host: match[1]});
    if ((match = /^โหลดได้ (\d+) ภาพ แต่งานยังไม่สมบูรณ์\n([\s\S]*)$/.exec(text))) return t('Downloaded {count} images, but the job is incomplete', {count: match[1]}) + '\n' + match[2];
    if ((match = /^ปรับขนาดภาพ (.+) ไม่สำเร็จ · ต้นฉบับยังอยู่ในโฟลเดอร์ ลองเลือกคุณภาพต้นฉบับ\n([\s\S]*)$/.exec(text))) return t('Could not resize {name} · Original preserved. Choose original quality.', {name: match[1]}) + '\n' + match[2];
    // Keep extractor diagnostics and user-provided text verbatim after the hint.
    const marker = '\n\nรายละเอียด: ';
    if (text.includes(marker)) {
      const index = text.indexOf(marker);
      return backend(text.slice(0, index)) + '\n\n' + t('Details: ') + text.slice(index + marker.length);
    }
    const installer = text.match(/(?:install_macos\.command|build_macos\.command \(build a new app\))/)?.[0];
    if (installer) return t(text.replace(installer, 'install.bat')).replace('install.bat', installer);
    return text;
  }
  window.StudioI18n = Object.freeze({t, backend, translatedValues, load, capture, translateStatic,
    get language() { return language; }, get languages() { return languages; }, get ready() { return ready; }});
})();
