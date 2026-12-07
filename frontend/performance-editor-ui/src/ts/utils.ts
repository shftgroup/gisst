export function format_timestamp(seconds: number) {
  // convert 0-1 position value to seconds, then format to 00:00:00
  const date = new Date(0);
  date.setSeconds(Math.round(seconds));
  const timestamp = date.toISOString().substring(11, 19);
  return timestamp;
}
