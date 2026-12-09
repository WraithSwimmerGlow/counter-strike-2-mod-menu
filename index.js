// counter-strike-2-notes — state dump (m7yd-69c42e)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[m7yd-69c42e]", list.join(", ")));
// ecvn-9a57
