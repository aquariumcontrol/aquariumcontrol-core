=========================
aquariumcontrol-core Docs
=========================

Component-level documentation, software requirements (``sw_req``), and
auto-extracted Rust code/test traceability artifacts for ``aquariumcontrol-core``.

This directory contains pure Sphinx-Needs RST sources without requiring a local
Python or Sphinx installation inside ``aquariumcontrol-core``. It is aggregated
and built centrally by ``aquariumcontrol-doc`` (Option B).

.. toctree::
   :maxdepth: 2

   components
   architecture
   developer_guide
   async_runtime
   temperature_gradient
   verification
   code_coverage
   ram_usage_analysis
   requirements/index
   generated_traces
   rustdoc
