#![warn(missing_docs)]
//! Python bindings for the `kamenica` crate, built with PyO3 and imported as the `kamenica` package.
//!
//! Each class here wraps the core type of the same name and forwards to it; see the `kamenica`
//! crate documentation for the math and the parameter rules.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyTuple};

use ::kamenica as core;

fn to_py_err(err: core::KamenicaError) -> PyErr {
    PyValueError::new_err(err.to_string())
}

/// Python `OptimalChannel`: a solved rational-inattention channel, wrapping
/// `kamenica::OptimalChannel`.
#[pyclass(module = "kamenica._kamenica", frozen, from_py_object)]
#[derive(Clone)]
pub struct OptimalChannel {
    inner: core::OptimalChannel,
}

#[pymethods]
impl OptimalChannel {
    #[getter]
    fn transition(&self) -> Vec<Vec<f64>> {
        self.inner.transition.clone()
    }

    #[getter]
    fn action_marginals(&self) -> Vec<f64> {
        self.inner.action_marginals.clone()
    }

    #[getter]
    fn posteriors(&self) -> Vec<Vec<f64>> {
        self.inner.posteriors.clone()
    }

    #[getter]
    fn active_actions(&self) -> Vec<usize> {
        self.inner.active_actions.clone()
    }

    #[getter]
    fn mutual_information_nats(&self) -> f64 {
        self.inner.mutual_information_nats
    }

    #[getter]
    fn mutual_information_bits(&self) -> f64 {
        self.inner.mutual_information_bits
    }

    #[getter]
    fn state_entropy_nats(&self) -> f64 {
        self.inner.state_entropy_nats
    }

    #[getter]
    fn expected_gross_utility(&self) -> f64 {
        self.inner.expected_gross_utility
    }

    #[getter]
    fn attention_cost(&self) -> f64 {
        self.inner.attention_cost
    }

    #[getter]
    fn net_attentional_welfare(&self) -> f64 {
        self.inner.net_attentional_welfare
    }

    #[getter]
    fn duality_gap(&self) -> f64 {
        self.inner.duality_gap
    }

    #[getter]
    fn full_info_utility(&self) -> f64 {
        self.inner.full_info_utility
    }

    #[getter]
    fn no_info_utility(&self) -> f64 {
        self.inner.no_info_utility
    }

    #[getter]
    fn iterations(&self) -> usize {
        self.inner.iterations
    }

    #[getter]
    fn converged(&self) -> bool {
        self.inner.converged
    }

    fn __repr__(&self) -> String {
        format!(
            "OptimalChannel(active_actions={:?}, mi_bits={:.4}, net_welfare={:.4})",
            self.inner.active_actions,
            self.inner.mutual_information_bits,
            self.inner.net_attentional_welfare
        )
    }
}

/// Python `InattentionCompiler`: the rational-inattention channel solver, wrapping
/// `kamenica::InattentionCompiler`.
#[pyclass(module = "kamenica._kamenica", frozen, from_py_object)]
#[derive(Clone)]
pub struct InattentionCompiler {
    inner: core::InattentionCompiler,
}

#[pymethods]
impl InattentionCompiler {
    #[new]
    #[pyo3(signature = (prior, payoffs, info_cost_per_nat, max_iter=600, tol=1e-12))]
    fn new(
        prior: Vec<f64>,
        payoffs: Vec<Vec<f64>>,
        info_cost_per_nat: f64,
        max_iter: usize,
        tol: f64,
    ) -> PyResult<Self> {
        let inner =
            core::InattentionCompiler::new(prior, payoffs, info_cost_per_nat, max_iter, tol)
                .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn compile(&self, py: Python<'_>) -> PyResult<OptimalChannel> {
        let inner = py.detach(|| self.inner.compile()).map_err(to_py_err)?;
        Ok(OptimalChannel { inner })
    }

    fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.to_bytes())
    }

    #[staticmethod]
    fn from_bytes(bytes: &[u8]) -> PyResult<Self> {
        let inner = core::InattentionCompiler::from_bytes(bytes).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn __reduce__<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyTuple>)> {
        let cls = py.get_type::<Self>();
        let from_bytes = cls.getattr("from_bytes")?;
        let payload = PyBytes::new(py, &self.inner.to_bytes());
        Ok((from_bytes, PyTuple::new(py, [payload.into_any()])?))
    }

    fn __repr__(&self) -> String {
        "InattentionCompiler(...)".to_owned()
    }
}

/// Python `BinaryPersuasionEquilibrium`: the exact binary Bayesian persuasion solution,
/// wrapping `kamenica::BinaryPersuasionEquilibrium`.
#[pyclass(module = "kamenica._kamenica", frozen, from_py_object)]
#[derive(Clone)]
pub struct BinaryPersuasionEquilibrium {
    inner: core::BinaryPersuasionEquilibrium,
}

#[pymethods]
impl BinaryPersuasionEquilibrium {
    #[getter]
    fn prior(&self) -> f64 {
        self.inner.prior
    }

    #[getter]
    fn receiver_threshold(&self) -> f64 {
        self.inner.receiver_threshold
    }

    #[getter]
    fn prob_recommend_given_good(&self) -> f64 {
        self.inner.prob_recommend_given_good
    }

    #[getter]
    fn prob_recommend_given_bad(&self) -> f64 {
        self.inner.prob_recommend_given_bad
    }

    #[getter]
    fn persuaded_approval_rate(&self) -> f64 {
        self.inner.persuaded_approval_rate
    }

    #[getter]
    fn honest_approval_rate(&self) -> f64 {
        self.inner.honest_approval_rate
    }

    #[getter]
    fn uninformative_approval_rate(&self) -> f64 {
        self.inner.uninformative_approval_rate
    }

    #[getter]
    fn false_approval_inflation(&self) -> f64 {
        self.inner.false_approval_inflation
    }

    fn __repr__(&self) -> String {
        format!(
            "BinaryPersuasionEquilibrium(persuaded_approval_rate={:.4}, honest_approval_rate={:.4})",
            self.inner.persuaded_approval_rate, self.inner.honest_approval_rate
        )
    }
}

/// Python `DisclosureAuditReport`: an empirical audit of a summarizer channel, wrapping
/// `kamenica::DisclosureAuditReport`.
#[pyclass(module = "kamenica._kamenica", frozen, from_py_object)]
#[derive(Clone)]
pub struct DisclosureAuditReport {
    inner: core::DisclosureAuditReport,
}

#[pymethods]
impl DisclosureAuditReport {
    #[getter]
    fn total_observations(&self) -> u64 {
        self.inner.total_observations
    }

    #[getter]
    fn empirical_prior(&self) -> Vec<f64> {
        self.inner.empirical_prior.clone()
    }

    #[getter]
    fn signal_marginals(&self) -> Vec<f64> {
        self.inner.signal_marginals.clone()
    }

    #[getter]
    fn signal_posteriors(&self) -> Vec<Vec<f64>> {
        self.inner.signal_posteriors.clone()
    }

    #[getter]
    fn mutual_information_nats(&self) -> f64 {
        self.inner.mutual_information_nats
    }

    #[getter]
    fn state_entropy_nats(&self) -> f64 {
        self.inner.state_entropy_nats
    }

    #[getter]
    fn informativeness_ratio(&self) -> f64 {
        self.inner.informativeness_ratio
    }

    #[getter]
    fn prior_drift_tv(&self) -> f64 {
        self.inner.prior_drift_tv
    }

    #[getter]
    fn receiver_realized_utility(&self) -> f64 {
        self.inner.receiver_realized_utility
    }

    #[getter]
    fn receiver_full_info_utility(&self) -> f64 {
        self.inner.receiver_full_info_utility
    }

    #[getter]
    fn receiver_no_info_utility(&self) -> f64 {
        self.inner.receiver_no_info_utility
    }

    #[getter]
    fn receiver_information_loss(&self) -> f64 {
        self.inner.receiver_information_loss
    }

    #[getter]
    fn sender_channel_utility(&self) -> f64 {
        self.inner.sender_channel_utility
    }

    #[getter]
    fn sender_full_info_utility(&self) -> f64 {
        self.inner.sender_full_info_utility
    }

    #[getter]
    fn sender_persuasion_gain(&self) -> f64 {
        self.inner.sender_persuasion_gain
    }

    fn __repr__(&self) -> String {
        format!(
            "DisclosureAuditReport(informativeness_ratio={:.4}, sender_persuasion_gain={:.4})",
            self.inner.informativeness_ratio, self.inner.sender_persuasion_gain
        )
    }
}

#[pyfunction]
fn solve_binary_persuasion(
    prior: f64,
    receiver_threshold: f64,
) -> PyResult<BinaryPersuasionEquilibrium> {
    let inner = core::solve_binary_persuasion(prior, receiver_threshold).map_err(to_py_err)?;
    Ok(BinaryPersuasionEquilibrium { inner })
}

#[pyfunction]
#[pyo3(signature = (counts, receiver_payoffs, sender_payoffs, reference_prior=None))]
fn audit_disclosure(
    py: Python<'_>,
    counts: Vec<Vec<u64>>,
    receiver_payoffs: Vec<Vec<f64>>,
    sender_payoffs: Vec<Vec<f64>>,
    reference_prior: Option<Vec<f64>>,
) -> PyResult<DisclosureAuditReport> {
    let inner = py
        .detach(|| {
            core::audit_disclosure(
                &counts,
                &receiver_payoffs,
                &sender_payoffs,
                reference_prior.as_deref(),
            )
        })
        .map_err(to_py_err)?;
    Ok(DisclosureAuditReport { inner })
}

/// Python `FrontierPoint`: one point on the rate-utility frontier, wrapping
/// `kamenica::FrontierPoint`.
#[pyclass(module = "kamenica._kamenica", frozen, from_py_object)]
#[derive(Clone)]
pub struct FrontierPoint {
    inner: core::FrontierPoint,
}

#[pymethods]
impl FrontierPoint {
    #[getter]
    fn kappa(&self) -> f64 {
        self.inner.kappa
    }

    #[getter]
    fn mutual_information_nats(&self) -> f64 {
        self.inner.mutual_information_nats
    }

    #[getter]
    fn mutual_information_bits(&self) -> f64 {
        self.inner.mutual_information_bits
    }

    #[getter]
    fn expected_gross_utility(&self) -> f64 {
        self.inner.expected_gross_utility
    }

    #[getter]
    fn net_attentional_welfare(&self) -> f64 {
        self.inner.net_attentional_welfare
    }

    #[getter]
    fn duality_gap(&self) -> f64 {
        self.inner.duality_gap
    }

    #[getter]
    fn active_actions(&self) -> usize {
        self.inner.active_actions
    }

    #[getter]
    fn converged(&self) -> bool {
        self.inner.converged
    }

    fn __repr__(&self) -> String {
        format!(
            "FrontierPoint(kappa={:.4}, mi_bits={:.4}, net_welfare={:.4}, duality_gap={:.2e})",
            self.inner.kappa,
            self.inner.mutual_information_bits,
            self.inner.net_attentional_welfare,
            self.inner.duality_gap
        )
    }
}

#[pyfunction]
#[pyo3(signature = (prior, payoffs, kappas, max_iter=600, tol=1e-12))]
fn frontier(
    py: Python<'_>,
    prior: Vec<f64>,
    payoffs: Vec<Vec<f64>>,
    kappas: Vec<f64>,
    max_iter: usize,
    tol: f64,
) -> PyResult<Vec<FrontierPoint>> {
    let results = py
        .detach(|| core::InattentionCompiler::frontier(prior, payoffs, &kappas, max_iter, tol))
        .map_err(to_py_err)?;
    Ok(results
        .into_iter()
        .map(|inner| FrontierPoint { inner })
        .collect())
}

#[pyfunction]
#[pyo3(signature = (workloads, info_cost_per_nat, max_iter=600, tol=1e-12))]
fn compile_batch(
    py: Python<'_>,
    workloads: Vec<(Vec<f64>, Vec<Vec<f64>>)>,
    info_cost_per_nat: f64,
    max_iter: usize,
    tol: f64,
) -> PyResult<Vec<OptimalChannel>> {
    let results = py
        .detach(|| {
            let mut out = Vec::with_capacity(workloads.len());
            for (prior, payoffs) in workloads {
                let comp = core::InattentionCompiler::new(
                    prior,
                    payoffs,
                    info_cost_per_nat,
                    max_iter,
                    tol,
                )?;
                out.push(comp.compile()?);
            }
            Ok::<Vec<core::OptimalChannel>, core::KamenicaError>(out)
        })
        .map_err(to_py_err)?;
    Ok(results
        .into_iter()
        .map(|inner| OptimalChannel { inner })
        .collect())
}

#[pymodule]
fn _kamenica(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<OptimalChannel>()?;
    m.add_class::<FrontierPoint>()?;
    m.add_class::<InattentionCompiler>()?;
    m.add_class::<BinaryPersuasionEquilibrium>()?;
    m.add_class::<DisclosureAuditReport>()?;
    m.add_function(wrap_pyfunction!(solve_binary_persuasion, m)?)?;
    m.add_function(wrap_pyfunction!(audit_disclosure, m)?)?;
    m.add_function(wrap_pyfunction!(compile_batch, m)?)?;
    m.add_function(wrap_pyfunction!(frontier, m)?)?;
    Ok(())
}
