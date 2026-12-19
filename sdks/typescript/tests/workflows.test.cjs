const assert = require('node:assert/strict');
const { test } = require('node:test');
const { NexusClient } = require('../dist');

test('runWorkflow posts pipeline and context to the workflow route', async (t) => {
  const response = { run_id: 'run-1', status: 'running' };
  const payload = { description: 'Build a todo app' };
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(url, 'http://localhost:8020/projects/project-1/workflows');
    assert.equal(options.method, 'POST');
    assert.deepEqual(JSON.parse(options.body), { pipeline: 'app-build', context: payload });
    return new Response(JSON.stringify(response));
  });
  const client = new NexusClient('http://localhost:8020', 'test-key');
  assert.deepEqual(await client.runWorkflow('project-1', 'app-build', payload), response);
});

test('runWorkflow accepts omitted context', async (t) => {
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(url, 'http://localhost:8020/projects/project-1/workflows');
    assert.deepEqual(JSON.parse(options.body), { pipeline: 'app-build' });
    return new Response('{}');
  });
  const client = new NexusClient('http://localhost:8020', 'test-key');
  await client.runWorkflow('project-1', 'app-build');
});
