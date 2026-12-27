// Where a number of wins falls on a bar with the human builds in the middle.

// A larger number widens the bar rather than running past its end.
export const reachOf = (least: number, values: number[]) => Math.max(least, ...values.map(Math.abs));

// In % from the losing end.
export const place = (value: number, reach: number) => 50 + (value / reach) * 50;
