import { SearchOutlined } from '@ant-design/icons';
import { Input } from 'antd';
import React, { useEffect, useRef, useState } from 'react';
import { useDebouncedValue } from '../../hooks/use-debounced-value';

const SEARCH_DEBOUNCE_MS = 350;
const SEARCH_MAX_LENGTH = 100;

interface IProps {
  value: string;
  placeholder: string;
  onChange: (value: string) => void;
  className?: string;
}

export const SearchInput: React.FC<IProps> = ({ value, placeholder, onChange, className = '' }) => {
  const [draft, setDraft] = useState(value);
  const debounced = useDebouncedValue(draft, SEARCH_DEBOUNCE_MS);
  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;

  useEffect(() => {
    setDraft(value);
  }, [value]);

  useEffect(() => {
    const normalized = debounced.trim();
    if (normalized !== value.trim()) {
      onChangeRef.current(normalized);
    }
  }, [debounced, value]);

  return (
    <Input
      allowClear
      value={draft}
      maxLength={SEARCH_MAX_LENGTH}
      placeholder={placeholder}
      prefix={<SearchOutlined className="search-input__icon text-slate-400!" />}
      onChange={(event) => setDraft(event.target.value)}
      className={`search-input__field ${className}`}
    />
  );
};
