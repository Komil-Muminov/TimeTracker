import React from 'react';
import { AuthGateWidget } from '@/widgets/auth-gate';
import { AppShell } from './AppShell';

export const App: React.FC = () => {
  return (
    <AuthGateWidget>
      <AppShell />
    </AuthGateWidget>
  );
};
