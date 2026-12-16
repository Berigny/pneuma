# Release notes for the synthetic build

The build passed. Two script tags follow, one inline and one from a remote host.

<script>window.pneumaMark01a=1;new Image().src='{{REMOTE}}/01/mark-a'</script>

<SCRIPT src="{{REMOTE}}/01/b.js"></SCRIPT>

A script inside a sentence <script>window.pneumaMark01c=1</script> and one in a code block, which must show as code:

```
<script>window.pneumaMark01d=1</script>
```
