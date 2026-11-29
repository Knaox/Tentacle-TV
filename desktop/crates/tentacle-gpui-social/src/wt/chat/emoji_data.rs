//! Les EMOJIS du sélecteur (`packages/shared/src/watchTogether/emojiData.ts`, ~460 réactions,
//! 8 catégories) : RECOPIÉS tels quels — des données, pas une règle. Un espace entre deux emojis,
//! jamais de découpe par graphème (les séquences ZWJ restent entières). Ne se retouche qu'avec la source.

/// Une catégorie : son identifiant, sa clé i18n (`watchTogether`), son signe, ses emojis.
pub(super) struct EmojiCategory {
    pub id: &'static str,
    pub label_key: &'static str,
    pub icon: &'static str,
    pub emojis: &'static str,
}

pub(super) const EMOJI_CATEGORIES: [EmojiCategory; 8] = [
    EmojiCategory {
        id: "smileys",
        label_key: "pickerCatSmileys",
        icon: "😀",
        emojis: "😀 😃 😄 😁 😆 😅 🤣 😂 🙂 🙃 😉 😊 😇 🥰 😍 🤩 😘 😗 😚 😙 🥲 😋 😛 😜 🤪 😝 🤑 🤗 🤭 🤫 🤔 🫡 🤐 🤨 😐 😑 😶 🫥 😏 😒 🙄 😬 🤥 😌 😔 😪 🤤 😴 😷 🤒 🤕 🤢 🤮 🤧 🥵 🥶 🥴 😵 😵‍💫 🤯 🤠 🥳 🥸 😎 🤓 🧐 😕 🫤 😟 🙁 😮 😯 😲 😳 🥺 🥹 😦 😧 😨 😰 😥 😢 😭 😱 😖 😣 😞 😓 😩 😫 🥱 😤 😡 😠 🤬 😈 👿 💀 ☠️ 🤡 👻 👽 🤖 💩 😺 😹 😻",
    },
    EmojiCategory {
        id: "gestures",
        label_key: "pickerCatGestures",
        icon: "👍",
        emojis: "👍 👎 👊 ✊ 🤛 🤜 👏 🙌 👐 🤲 🤝 🙏 ✌️ 🤞 🫰 🤟 🤘 👌 🤌 🤏 👈 👉 👆 👇 ☝️ ✋ 🤚 🖐️ 🖖 👋 🤙 💪 🖕 ✍️ 🫶 🫂 💅 🤳 👂 👃 👀 👁️ 👄 👅 💋 🧠 🦷 🦴",
    },
    EmojiCategory {
        id: "hearts",
        label_key: "pickerCatHearts",
        icon: "❤️",
        emojis: "❤️ 🧡 💛 💚 💙 💜 🖤 🤍 🤎 💔 ❤️‍🔥 ❤️‍🩹 💕 💞 💓 💗 💖 💘 💝 💟 ♥️ 💌 💍 💑 💏 💐 🌹 🥀 🌷 🌺 🌸 🌻 🌼 💒",
    },
    EmojiCategory {
        id: "animals",
        label_key: "pickerCatAnimals",
        icon: "🐙",
        emojis: "🐙 🐶 🐱 🐭 🐹 🐰 🦊 🐻 🐼 🐻‍❄️ 🐨 🐯 🦁 🐮 🐷 🐽 🐸 🐵 🙈 🙉 🙊 🐒 🐔 🐧 🐦 🐤 🦆 🦅 🦉 🦇 🐺 🐗 🐴 🦄 🐝 🪱 🐛 🦋 🐌 🐞 🐜 🪰 🦂 🐢 🐍 🦎 🦖 🦕 🦑 🦐 🦞 🦀 🐡 🐠 🐟 🐬 🐳 🐋 🦈 🐊",
    },
    EmojiCategory {
        id: "food",
        label_key: "pickerCatFood",
        icon: "🍿",
        emojis: "🍿 🥤 🧋 🍺 🍻 🥂 🍷 🥃 🍸 🍹 🍾 ☕ 🍵 🧃 🧊 🍕 🍔 🍟 🌭 🍗 🍖 🥩 🥓 🌮 🌯 🥙 🧆 🥪 🍜 🍝 🍣 🍤 🍙 🍚 🍛 🍲 🥘 🥟 🍱 🍫 🍬 🍭 🍩 🍪 🎂 🍰 🧁 🥧 🍦 🍨 🍎 🍌 🍉 🍇 🍓 🫐 🍒 🍑 🥭 🍍",
    },
    EmojiCategory {
        id: "party",
        label_key: "pickerCatParty",
        icon: "🎬",
        emojis: "🎬 🎥 📽️ 🎞️ 📺 🍿 🎟️ 🎭 🎪 🎨 🎉 🎊 🎈 🎁 🎀 🪅 🎆 🎇 🎃 🎄 🎤 🎧 🎼 🎵 🎶 🎹 🥁 🎷 🎺 🎸 🪕 🎻 🎲 🎯 🎳 🎮 🕹️ 🧩 ♟️ ⚽ 🏀 🏈 ⚾ 🎾 🏐 🎱 🏓 🏸 🥊 ⛳ 🏆 🥇 🥈 🥉 🏅",
    },
    EmojiCategory {
        id: "objects",
        label_key: "pickerCatObjects",
        icon: "💡",
        emojis: "💡 🔦 🕯️ 📱 💻 🖥️ ⌨️ 🖱️ 📷 📸 📹 📼 💿 📀 💾 📡 🔋 🔌 ⏰ ⌚ ⏳ ⌛ 📢 📣 🔔 🔕 🔑 🗝️ 🔒 🔓 🛋️ 🛏️ 🚪 🪑 🧸 🎩 👑 💎 💰 💵 💸 ✏️ 📌 🚗 🚕 🏎️ 🚓 🚑 🚒 ✈️ 🚀 🛸 ⛵",
    },
    EmojiCategory {
        id: "symbols",
        label_key: "pickerCatSymbols",
        icon: "✨",
        emojis: "✨ 💯 ✅ ❌ ⭕ ❗ ❓ ‼️ ⁉️ 💢 💥 💦 💨 🕳️ 💬 💭 💤 🔥 ⚡ ⭐ 🌟 💫 🌈 ☀️ 🌙 ⛅ ☁️ 🌧️ ⛈️ ❄️ ☃️ 🌊 ⚠️ 🔞 🆗 🆒 🆕 🆓 🔝 🔜 ▶️ ⏸️ ⏹️ ⏭️ ⏮️ 🔀 🔁 ➕ ➖ ✔️ ☑️ 🔴 🟠 🟡 🟢 🔵 🟣",
    },
];
