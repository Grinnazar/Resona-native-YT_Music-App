#!/bin/bash
# bl.sh <args>: Blender without a window, only the lines that matter
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
"$BLENDER" -b --factory-startup "$@" 2>&1 | grep -v -E "^$|^Blender |Blender quit|Read blend|HIPEW|Saved:|Time:|Fra:|Deprecation|use_nodes|[bB]aking map|Call .save|Warning: region"
exit "${PIPESTATUS[0]}"
