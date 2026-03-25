import { Route } from '@solidjs/router';
import { lazy } from 'solid-js';
import Layout from './components/Layout';

const Home = lazy(() => import('./routes/Home'));
const Plugins = lazy(() => import('./routes/Plugins'));
const PluginDetail = lazy(() => import('./routes/PluginDetail'));
const Marketplace = lazy(() => import('./routes/Marketplace'));
const Settings = lazy(() => import('./routes/Settings'));

export default function App() {
  return (
    <Layout>
      <Route path="/" component={Home} />
      <Route path="/plugins" component={Plugins} />
      <Route path="/plugins/:id" component={PluginDetail} />
      <Route path="/marketplace" component={Marketplace} />
      <Route path="/settings" component={Settings} />
    </Layout>
  );
}
