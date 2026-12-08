import { DownloadOutlined } from '@ant-design/icons';
import { Button } from 'antd';
import React, { useMemo } from 'react';
import { buildUrl, getBrowserTimezone, TQueryParams } from '../../lib/build-url';
import { Tooltip } from '../Tooltip';

interface IProps {
  url: string;
  params?: TQueryParams;
  hint: string;
  label?: string;
  disabled?: boolean;
}

export const ExportButton: React.FC<IProps> = ({ url, params, hint, label = 'CSV', disabled = false }) => {
  const href = useMemo(() => buildUrl(url, { ...params, timezone: getBrowserTimezone() }), [url, params]);

  return (
    <Tooltip title={hint}>
      <Button
        href={href}
        download
        disabled={disabled}
        icon={<DownloadOutlined />}
        className="export-button__link border-emerald-300! text-emerald-700! hover:bg-emerald-50! font-medium!"
      >
        {label}
      </Button>
    </Tooltip>
  );
};
