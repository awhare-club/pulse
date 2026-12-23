import type { ButtonHTMLAttributes } from "react";
import "./ui.css";

type Props = ButtonHTMLAttributes<HTMLButtonElement> & { variant?: "primary" | "quiet" };

/** Primary is the one action that matters on screen; quiet is everything else. */
export function Button({ variant = "quiet", className = "", ...props }: Props) {
  return <button type="button" className={`btn btn-${variant} ${className}`} {...props} />;
}
