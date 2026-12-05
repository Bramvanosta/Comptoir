import { useEffect, useState } from "react";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";

/** The number of days after which a price is old before the station's setting is read: 90. */
export const DEFAULT_OLD_PRICE_DAYS = 90;

/** Whether a price so many days old is old, given the days after which a price grows old. */
export function isOld(daysOld: number, days: number): boolean {
  return daysOld > days;
}

/**
 * The number of days after which a price is old, a preference of the station read once the
 * screen opens: 90 until it is read, and when it cannot be.
 */
export function useOldPriceDays(): number {
  const [days, setDays] = useState(DEFAULT_OLD_PRICE_DAYS);
  useEffect(() => {
    let isCurrent = true;
    void sent(() => answerOrError(desktopApi.readOldPriceSetting())).then((read) => {
      if (isCurrent && "data" in read) {
        setDays(read.data.days);
      }
    });
    return () => {
      isCurrent = false;
    };
  }, []);
  return days;
}
