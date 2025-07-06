import { useState } from "react";
import Tooltip from "./Tooltip";

type InputProps = {
  label: string;
  value: string;
  onChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
  placeholder: string;
  name: string;
  id: string;
  required?: boolean;
  disabled?: boolean;
  tooltip?: string;
};

export default function FormInput({
  value,
  onChange,
  placeholder,
  name,
  label,
  id,
  required = false,
  disabled = false,
  tooltip,
}: InputProps) {
  const [isTouched, setIsTouched] = useState(false);
  const [showTooltip, setShowTooltip] = useState(false);

  const handleBlur = () => setIsTouched(true);
  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (!isTouched) setIsTouched(true);
    onChange(e);
  };

  const showErrorBorder = required && isTouched && !value;
  return (
    <div>
      <label
        htmlFor={id}
        className="block text-sm font-medium text-gray-400 mb-1 relative"
      >
        {label}
        {required && (
          <span className="text-red-500 ml-1 top-[-0.2em] relative">*</span>
        )}
      </label>
      <Tooltip text={tooltip || ""} show={showTooltip}>
        <div
          onMouseEnter={() => tooltip && setShowTooltip(true)}
          onMouseLeave={() => tooltip && setShowTooltip(false)}
        >
          <input
            type="text"
            id={id}
            name={name}
            value={value}
            onChange={handleChange}
            onBlur={handleBlur}
            disabled={disabled}
            placeholder={placeholder}
            className={`
              w-full px-3 py-2 bg-gray-800 border rounded-md 
              focus:outline-none text-white
              ${
                disabled
                  ? "bg-gray-200 text-gray-400 cursor-not-allowed"
                  : "bg-gray-800 text-white"
              }
              ${
                showErrorBorder
                  ? "border-red-500 focus:ring-2 focus:ring-red-500"
                  : "border-gray-700 focus:ring-2 focus:ring-blue-500"
              }
            `}
          />
        </div>
      </Tooltip>
    </div>
  );
}
