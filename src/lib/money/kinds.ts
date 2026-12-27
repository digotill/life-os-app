// The small drawing of a kind of spending, found by the words in its name. No imports, so node can test it.
const KINDS: [RegExp, string][] = [
  [/rent|home|house|mortgage|council|flat/, "M4 11.2L12 4.2l8 7M6 10v9.8h12V10M10.3 19.8v-5h3.4v5"],
  [/grocer|supermarket|food shop/, "M3.5 5h2.6l2 10.2h9.4L19.6 8H6.8M9.4 19.4h.1M16 19.4h.1"],
  [/coffee|cafe|drink|pub\b|bar\b/, "M5 9h11.5v5.5a4.5 4.5 0 0 1-4.5 4.5H9.5A4.5 4.5 0 0 1 5 14.5zM16.5 10.5h1.3a2.2 2.2 0 0 1 0 4.4h-1.4M8.5 3.5v2.5M12.5 3.5v2.5"],
  [/eat|restaurant|takeaway|food|meal|lunch/, "M7.5 4v5.2M5 4v3.6c0 2 5 2 5 0V4M7.5 9.2V20M16.8 20V4c-3 1-3.4 6-2.6 9h2.6"],
  [/transport|train|bus\b|taxi|uber|car\b|petrol|fuel|tube/, "M6.5 4.5h11q1.8 0 1.8 1.8v9.4H4.7V6.3q0-1.8 1.8-1.8zM4.7 11h14.6M7.6 19.5l1-3.6M16.4 19.5l-1-3.6"],
  [/travel|holiday|trip|flight|hotel/, "M5 8.5h14v11H5zM9 8.3V5h6v3.3M9 8.5v11M15 8.5v11"],
  [/subscription|membership/, "M18.6 9A7 7 0 0 0 6 8M5.4 15A7 7 0 0 0 18 16M6 4.4V8h3.6M18 19.6V16h-3.6"],
  [/phone|mobile|internet|broadband|wifi/, "M8.5 3.5h7q1.5 0 1.5 1.5v14q0 1.5-1.5 1.5h-7Q7 20.5 7 19V5q0-1.5 1.5-1.5zM11 17.5h2"],
  [/cloth|shoes|fashion/, "M8.5 4.5L4 7.6l1.8 3.6L8 10v9.5h8V10l2.2 1.2L20 7.6l-4.5-3.1Q12 7.6 8.5 4.5z"],
  [/fun|going out|cinema|entertain|leisure|hobb|event|ticket/, "M4.5 7.5h15v3a1.8 1.8 0 0 0 0 3.4v3h-15v-3a1.8 1.8 0 0 0 0-3.4zM14 7.5v9.4"],
  [/game|gaming/, "M7.5 8h9c2.5 0 3.3 1.7 3.8 4.5.5 3 .3 4.7-1.2 4.7-1.3 0-1.9-1.5-3-3H7.9c-1.1 1.5-1.7 3-3 3-1.5 0-1.7-1.7-1.2-4.7C4.2 9.7 5 8 7.5 8zM8.5 10v2.6M7.2 11.3h2.6M15.5 11.3h.1"],
  [/health|gym|fitness|sport|pharmac|doctor|dentist/, "M12 19.4C5.6 15 4 11.8 4.4 8.8 5 5.2 9.8 4.6 12 8c2.2-3.4 7-2.8 7.6.8.4 3-1.2 6.2-7.6 10.6z"],
  [/hair|beauty|self.?care|personal/, "M7.3 16a2.3 2.3 0 1 0 0 4.6 2.3 2.3 0 0 0 0-4.6zM16.7 16a2.3 2.3 0 1 0 0 4.6 2.3 2.3 0 0 0 0-4.6zM8.5 16.3L16 4M15.5 16.3L8 4"],
  [/gift|present|birthday|charity|donat/, "M5 11h14v9H5zM3.8 7.5h16.4V11H3.8zM12 7.5V20M12 7.3C9 7.3 7.5 6.4 7.7 5c.3-1.7 3.7-1.5 4.3 2.3C12.6 3.5 16 3.3 16.3 5c.2 1.4-1.3 2.3-4.3 2.3z"],
  [/uni|school|course|learn|book|educat|tuition/, "M12 7C9.8 5.3 7 4.7 4 5v12.5c3-.3 5.8.3 8 2 2.2-1.7 5-2.3 8-2V5c-3-.3-5.8.3-8 2zM12 7v12.3"],
  [/shop|amazon|thing/, "M5.5 8.3h13l1.3 11.7H4.2zM8.7 10.5V7a3.3 3.3 0 0 1 6.6 0v3.5"],
  [/bill|utilit|electric|energy|gas\b|water|tax|insurance|fee/, "M6.5 3.8h11v16.4l-2.2-1.5-1.7 1.5-1.6-1.5-1.6 1.5-1.7-1.5-2.2 1.5zM9.5 8.5h5M9.5 12h5"],
  [/pet|dog|cat\b|vet/, "M12 12.5c-2.6 0-5 2.7-5 4.9 0 2.9 3.2 1.7 5 1.7s5 1.2 5-1.7c0-2.2-2.4-4.9-5-4.9zM5.8 10.5v.8M9.5 6.5v1M14.5 6.5v1M18.2 10.5v.8"],
  [/cash|atm/, "M3.8 7h16.4v10.5H3.8zM12 9.8a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM6.8 12.2h.1M17.2 12.2h.1"],
  [/^uncategorised$/, "M9 9.2c.3-3.8 6.2-3.6 6 .2-.1 2.2-3 2.4-3 4.8M12 18.4h.1"],
];
const TAG = "M4.5 11.8V5q0-.5.5-.5h6.8l7.7 7.7-7.3 7.3zM8.3 8.3h.1";
export const kindIcon = (name: string) => KINDS.find(([re]) => re.test(name.trim().toLowerCase()))?.[1] ?? TAG;
