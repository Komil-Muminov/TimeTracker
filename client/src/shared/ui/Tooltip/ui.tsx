import { Tooltip as AntdTooltip, TooltipProps } from 'antd';
import React from 'react';

type TProps = TooltipProps & {
  children: React.ReactElement;
};

export const Tooltip: React.FC<TProps> = ({ children, ...restProps }) => {
  return <AntdTooltip {...restProps}>{children}</AntdTooltip>;
};
