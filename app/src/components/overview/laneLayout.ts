/** body height the lanes can use for `n` apps (at most 8 lanes of 36px + the time axis); the rest goes back to the list */
export const lanesNeed = (n: number) => Math.min(8, n) * 36 + 14;
