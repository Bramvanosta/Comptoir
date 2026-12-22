import type { ReactElement } from "react";
import type { BreakEvenMark, FigureTone } from "../api/bindings.ts";

/**
 * The ruler of the break-even (`Previsionnel-synthese`): the turnover forecast filled on a track in
 * its tone, what it says above the end of the fill, and each mark across the track with what it
 * says under it, the first centred on its mark and the others ending on theirs. Drawn as SVG whose
 * places are attributes, on a ruler of 100 the core draws (`fill`, `at`): the policy of the page
 * refuses a style. Assistive technology hears it as an image named by what it says, the turnover
 * forecast then each mark, joined as `label` gives them.
 */
export function BreakEvenRuler({
  label,
  value,
  tone,
  fill,
  marks,
}: {
  /** What the ruler says to assistive technology. */
  readonly label: string;
  readonly value: string;
  readonly tone: FigureTone;
  readonly fill: string;
  readonly marks: readonly BreakEvenMark[];
}): ReactElement {
  return (
    <svg className="forecast-ruler" data-tone={tone} role="img" aria-label={label}>
      <rect className="forecast-ruler-track" x="0" y="30" width="100%" height="14" rx="7" />
      <rect className="forecast-ruler-fill" x="0" y="30" width={`${fill}%`} height="14" rx="7" />
      <text className="forecast-ruler-value" x={`${fill}%`} y="20" textAnchor="end">
        {value}
      </text>
      {marks.map((mark, index) => (
        <g key={mark.label}>
          <line
            className="forecast-ruler-mark"
            x1={`${mark.at}%`}
            x2={`${mark.at}%`}
            y1="26"
            y2="48"
          />
          <text
            className="forecast-ruler-label"
            x={`${mark.at}%`}
            y="64"
            textAnchor={index === 0 ? "middle" : "end"}
          >
            {mark.label}
          </text>
        </g>
      ))}
    </svg>
  );
}
