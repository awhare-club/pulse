import { formatBytes } from "../results/format";
import { Button } from "../ui/Button";
import type { Plan } from "./api";
import { PRESETS, SIZE_OPTIONS, planSeconds, presetOf } from "./presets";
import "./benchmark.css";

type Props = {
  plan: Plan;
  onPlan: (plan: Plan) => void;
  running: boolean;
  canStart: boolean;
  onStart: () => void;
  onStop: () => void;
};

/** What to read and for how long, and the one button that starts or stops it. */
export function PlanPanel({ plan, onPlan, running, canStart, onStart, onStop }: Props) {
  const preset = presetOf(plan);
  const toggle = (size: number) => {
    const sizes = plan.sizes.includes(size) ? plan.sizes.filter((s) => s !== size) : [...plan.sizes, size];
    onPlan({ ...plan, sizes: sizes.sort((a, b) => a - b) });
  };

  return (
    <aside className="plan">
      <section className="plan-group">
        <h3 className="plan-label">Preset</h3>
        <div className="plan-presets" role="radiogroup">
          {PRESETS.map((p) => (
            <button
              key={p.id}
              role="radio"
              aria-checked={preset === p.id}
              className="plan-option"
              disabled={running}
              onClick={() => onPlan(p.plan)}
            >
              {p.label}
            </button>
          ))}
        </div>
      </section>

      <section className="plan-group">
        <h3 className="plan-label">Read sizes</h3>
        <div className="plan-sizes">
          {SIZE_OPTIONS.map((size) => (
            <button
              key={size}
              role="checkbox"
              aria-checked={plan.sizes.includes(size)}
              className="plan-option num"
              disabled={running || (plan.sizes.length === 1 && plan.sizes.includes(size))}
              onClick={() => toggle(size)}
            >
              {formatBytes(size)}
            </button>
          ))}
        </div>
      </section>

      <section className="plan-group">
        <label className="plan-label" htmlFor="plan-seconds">
          Time per size <span className="plan-value num">{plan.secondsPerSize} s</span>
        </label>
        <input
          id="plan-seconds"
          type="range"
          min={1}
          max={60}
          value={plan.secondsPerSize}
          disabled={running}
          onChange={(e) => onPlan({ ...plan, secondsPerSize: Number(e.target.value) })}
        />
      </section>

      <div className="plan-footer">
        <span className="plan-total num">About {planSeconds(plan)} s</span>
        {running ? (
          <Button onClick={onStop}>Stop</Button>
        ) : (
          <Button variant="primary" disabled={!canStart} onClick={onStart}>
            Start test
          </Button>
        )}
      </div>
    </aside>
  );
}
