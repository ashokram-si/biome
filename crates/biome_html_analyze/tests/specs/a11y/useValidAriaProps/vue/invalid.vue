<!-- should generate diagnostics -->
<template>
<div :aria-labell="value"></div>
<div v-bind:aria-lorem="value"></div>
<input :aria-labeledby="labelId" />
<input v-bind:aria-describeby="hintId" />
<!-- the element already has the closest attribute, so the fix removes the attribute -->
<input aria-labelledby="name-label" :aria-labeledby="labelId" />
</template>
